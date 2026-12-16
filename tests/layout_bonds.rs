use std::collections::HashSet;

use fin_ui::core::layout::{
    AxisRange, BpsBand, DEFAULT_BPS_THRESHOLD, DualAxisBounds, LayoutError, RankBar,
    StackedSegment, bps_band, downsample_indices, dual_axis_bounds, padded_range,
    project_right_to_left, rank_bars, stacked_bar_line_layout,
};

fn assert_approx(actual: f64, expected: f64, tol: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= tol,
        "expected {expected} ± {tol}, got {actual}"
    );
}

mod bps_band_tests {
    use super::*;

    #[test]
    fn exact_five_band_boundaries_with_default_threshold() {
        assert_eq!(bps_band(-12.5, 5.0), Some(BpsBand::DeepTight));
        assert_eq!(bps_band(-5.0, 5.0), Some(BpsBand::DeepTight));
        assert_eq!(bps_band(-4.999, 5.0), Some(BpsBand::Tight));
        assert_eq!(bps_band(-0.001, 5.0), Some(BpsBand::Tight));
        assert_eq!(bps_band(-0.0, 5.0), Some(BpsBand::Flat));
        assert_eq!(bps_band(0.0, 5.0), Some(BpsBand::Flat));
        assert_eq!(bps_band(0.001, 5.0), Some(BpsBand::Wide));
        assert_eq!(bps_band(4.999, 5.0), Some(BpsBand::Wide));
        assert_eq!(bps_band(5.0, 5.0), Some(BpsBand::DeepWide));
        assert_eq!(bps_band(22.0, 5.0), Some(BpsBand::DeepWide));
    }

    #[test]
    fn custom_and_fallback_thresholds() {
        assert_eq!(DEFAULT_BPS_THRESHOLD, 5.0);

        // Custom positive threshold.
        assert_eq!(bps_band(-9.9, 10.0), Some(BpsBand::Tight));
        assert_eq!(bps_band(-10.0, 10.0), Some(BpsBand::DeepTight));
        assert_eq!(bps_band(9.9, 10.0), Some(BpsBand::Wide));
        assert_eq!(bps_band(10.0, 10.0), Some(BpsBand::DeepWide));

        // Non-positive and non-finite thresholds fall back to 5.0.
        for bad_threshold in [0.0, -0.0, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(bps_band(-5.0, bad_threshold), Some(BpsBand::DeepTight));
            assert_eq!(bps_band(-4.9, bad_threshold), Some(BpsBand::Tight));
            assert_eq!(bps_band(0.0, bad_threshold), Some(BpsBand::Flat));
            assert_eq!(bps_band(4.9, bad_threshold), Some(BpsBand::Wide));
            assert_eq!(bps_band(5.0, bad_threshold), Some(BpsBand::DeepWide));
        }
    }

    #[test]
    fn non_finite_bps_returns_none_and_bands_are_hashable_and_symmetric() {
        assert_eq!(bps_band(f64::NAN, 5.0), None);
        assert_eq!(bps_band(f64::INFINITY, 5.0), None);
        assert_eq!(bps_band(f64::NEG_INFINITY, 5.0), None);

        let all: HashSet<BpsBand> = [
            BpsBand::DeepTight,
            BpsBand::Tight,
            BpsBand::Flat,
            BpsBand::Wide,
            BpsBand::DeepWide,
        ]
        .into_iter()
        .collect();
        assert_eq!(all.len(), 5);

        for x in [0.0, 0.25, 2.5, 4.99, 5.0, 5.01, 50.0] {
            let mirror = match bps_band(x, 5.0).unwrap() {
                BpsBand::DeepTight => BpsBand::DeepWide,
                BpsBand::Tight => BpsBand::Wide,
                BpsBand::Flat => BpsBand::Flat,
                BpsBand::Wide => BpsBand::Tight,
                BpsBand::DeepWide => BpsBand::DeepTight,
            };
            assert_eq!(bps_band(-x, 5.0), Some(mirror));
        }
    }
}

mod downsample_tests {
    use super::*;

    #[test]
    fn edge_and_small_cases() {
        assert_eq!(downsample_indices(0, 0), Vec::<usize>::new());
        assert_eq!(downsample_indices(0, 10), Vec::<usize>::new());
        assert_eq!(downsample_indices(10, 0), Vec::<usize>::new());
        assert_eq!(downsample_indices(1, 1), vec![0]);
        assert_eq!(downsample_indices(1, 10), vec![0]);
        assert_eq!(downsample_indices(5, 1), vec![0]);
        assert_eq!(downsample_indices(5, 2), vec![0, 4]);
        assert_eq!(downsample_indices(5, 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(downsample_indices(5, 10), vec![0, 1, 2, 3, 4]);
        assert_eq!(downsample_indices(10, 4), vec![0, 3, 6, 9]);
        assert_eq!(downsample_indices(11, 4), vec![0, 3, 7, 10]);
    }

    #[test]
    fn preserves_endpoints_and_strict_monotonicity_across_grid() {
        for len in 0..=60 {
            for max_points in 0..=30 {
                let idx = downsample_indices(len, max_points);
                let expected_len = len.min(max_points);
                assert_eq!(
                    idx.len(),
                    expected_len,
                    "len={len}, max_points={max_points}, idx={idx:?}"
                );
                assert!(
                    idx.windows(2).all(|w| w[0] < w[1]),
                    "not strictly increasing for len={len}, max_points={max_points}: {idx:?}"
                );
                assert!(idx.iter().all(|&i| i < len));
                if len > 0 && max_points >= 1 {
                    assert_eq!(idx[0], 0);
                }
                if len > 0 && max_points >= 2 {
                    assert_eq!(*idx.last().unwrap(), len - 1);
                }
            }
        }
    }

    #[test]
    fn large_intraday_bond_series() {
        let idx = downsample_indices(10_000, 240);
        assert_eq!(idx.len(), 240);
        assert_eq!(idx[0], 0);
        assert_eq!(*idx.last().unwrap(), 9_999);
        assert!(idx.windows(2).all(|w| w[0] < w[1]));
    }
}

mod dual_axis_tests {
    use super::*;

    #[test]
    fn padded_range_normal_and_filtered_inputs() {
        let values = [
            None,
            Some(f64::NAN),
            Some(98.0),
            Some(f64::INFINITY),
            Some(102.0),
            Some(f64::NEG_INFINITY),
        ];
        let r = padded_range(&values, 0.12).unwrap();
        assert_approx(r.min, 97.52, 1e-12);
        assert_approx(r.max, 102.48, 1e-12);
        assert_approx(r.span(), 4.96, 1e-12);

        // Zero, negative, and non-finite pad_ratio clamp to zero padding.
        for zero_pad in [0.0, -0.2, f64::NAN, f64::INFINITY] {
            let exact = padded_range(&values, zero_pad).unwrap();
            assert_eq!(exact, AxisRange::new(98.0, 102.0));
        }

        // Empty or all missing/non-finite returns None.
        assert_eq!(padded_range(&[], 0.1), None);
        assert_eq!(
            padded_range(&[None, Some(f64::NAN), Some(f64::INFINITY)], 0.1),
            None
        );
    }

    #[test]
    fn padded_range_flat_constant_series_has_nonzero_symmetric_span() {
        for (constant, pad) in [
            (100.0, 0.12),
            (100.0, 0.0),
            (4.5, 0.1),
            (-2.5, 0.1),
            (0.0, 0.1),
            (-0.0, 0.0),
            (1e20, 0.1),
        ] {
            let r = padded_range(&[None, Some(constant), Some(constant)], pad).unwrap();
            assert!(r.min.is_finite() && r.max.is_finite());
            assert!(
                r.min < constant && constant < r.max,
                "constant={constant}, pad={pad}, range={r:?}"
            );
            assert!(r.span() > 0.0);
            let left_dist = constant - r.min;
            let right_dist = r.max - constant;
            assert_approx(left_dist, right_dist, 1e-12 * constant.abs().max(1.0));
            assert!(!(r.min == 0.0 && r.min.is_sign_negative()));
            assert!(!(r.max == 0.0 && r.max.is_sign_negative()));
        }

        // Zero constant expands to [-1.0, 1.0].
        assert_eq!(
            padded_range(&[Some(0.0)], 0.1),
            Some(AxisRange::new(-1.0, 1.0))
        );
    }

    #[test]
    fn dual_axis_bounds_and_projection() {
        let prices = [Some(98.0), Some(100.0), Some(102.0)];
        let yields = [Some(5.2), Some(4.8), Some(4.4)];
        let bounds = dual_axis_bounds(&prices, &yields, 0.1).unwrap();

        assert_approx(bounds.left.min, 97.6, 1e-12);
        assert_approx(bounds.left.max, 102.4, 1e-12);
        assert_approx(bounds.right.min, 4.32, 1e-12);
        assert_approx(bounds.right.max, 5.28, 1e-12);

        // Endpoints and midpoint map cleanly.
        assert_eq!(
            project_right_to_left(bounds.right.min, bounds),
            bounds.left.min
        );
        assert_eq!(
            project_right_to_left(bounds.right.max, bounds),
            bounds.left.max
        );
        assert_approx(project_right_to_left(4.8, bounds), 100.0, 1e-12);
        assert_approx(project_right_to_left(5.04, bounds), 101.2, 1e-12);

        // Linear extrapolation works outside the observed bounds.
        let manual = DualAxisBounds {
            left: AxisRange::new(90.0, 110.0),
            right: AxisRange::new(4.0, 6.0),
        };
        assert_approx(project_right_to_left(7.0, manual), 120.0, 1e-12);
        assert_approx(project_right_to_left(3.0, manual), 80.0, 1e-12);

        // Inverted right axis (higher price aligned with lower yield).
        let inverted = DualAxisBounds {
            left: AxisRange::new(98.0, 102.0),
            right: AxisRange::new(6.0, 4.0),
        };
        assert_eq!(project_right_to_left(6.0, inverted), 98.0);
        assert_eq!(project_right_to_left(4.0, inverted), 102.0);
        assert_approx(project_right_to_left(5.0, inverted), 100.0, 1e-12);

        // Degenerate right axis falls back to midpoint of left axis without NaN.
        let degenerate = DualAxisBounds {
            left: AxisRange::new(98.0, 102.0),
            right: AxisRange::new(5.0, 5.0),
        };
        assert_eq!(project_right_to_left(5.0, degenerate), 100.0);

        // Non-finite input produces NaN.
        assert!(project_right_to_left(f64::NAN, manual).is_nan());
        assert!(project_right_to_left(f64::INFINITY, manual).is_nan());

        // Missing side in dual_axis_bounds returns None.
        assert_eq!(
            dual_axis_bounds(&prices, &[None, Some(f64::NAN)], 0.1),
            None
        );
        assert_eq!(dual_axis_bounds(&[], &yields, 0.1), None);
    }

    #[test]
    fn extreme_span_projection_stays_finite() {
        let bounds = DualAxisBounds {
            left: AxisRange::new(-1.5e308, 1.5e308),
            right: AxisRange::new(-1.5e308, 1.5e308),
        };
        assert_approx(project_right_to_left(0.0, bounds), 0.0, 1e-12);
        assert_eq!(project_right_to_left(-1.5e308, bounds), -1.5e308);
        assert_eq!(project_right_to_left(1.5e308, bounds), 1.5e308);
    }
}

mod stacked_bar_line_tests {
    use super::*;

    #[test]
    fn stacks_cumulative_segments_and_computes_line_range() {
        let real_estate: &[f64] = &[12.0, 28.5, 15.0];
        let lgfv: &[f64] = &[3.0, 0.0, 5.5];
        let financial: &[f64] = &[2.5, 4.0, 1.5];
        let total_line = [Some(17.5), Some(32.5), Some(22.0)];

        let layout =
            stacked_bar_line_layout(3, &[real_estate, lgfv, financial], &total_line).unwrap();

        assert_eq!(layout.columns.len(), 3);
        assert_approx(layout.max_bar_total, 32.5, 1e-12);
        assert_eq!(layout.line_range, Some(AxisRange::new(17.5, 32.5)));

        // Period 0: 12.0 + 3.0 + 2.5 = 17.5.
        let c0 = &layout.columns[0];
        assert_eq!(c0.period_index, 0);
        assert_approx(c0.total, 17.5, 1e-12);
        assert_eq!(
            c0.segments,
            vec![
                StackedSegment {
                    series_index: 0,
                    y0: 0.0,
                    y1: 12.0,
                    value: 12.0,
                },
                StackedSegment {
                    series_index: 1,
                    y0: 12.0,
                    y1: 15.0,
                    value: 3.0,
                },
                StackedSegment {
                    series_index: 2,
                    y0: 15.0,
                    y1: 17.5,
                    value: 2.5,
                },
            ]
        );

        // Period 1: lgfv is 0.0 so only series 0 and series 2 emit segments.
        let c1 = &layout.columns[1];
        assert_eq!(c1.period_index, 1);
        assert_approx(c1.total, 32.5, 1e-12);
        assert_eq!(c1.segments.len(), 2);
        assert_eq!(c1.segments[0].series_index, 0);
        assert_approx(c1.segments[0].y0, 0.0, 1e-12);
        assert_approx(c1.segments[0].y1, 28.5, 1e-12);
        assert_eq!(c1.segments[1].series_index, 2);
        assert_approx(c1.segments[1].y0, 28.5, 1e-12);
        assert_approx(c1.segments[1].y1, 32.5, 1e-12);
    }

    #[test]
    fn ignores_non_finite_values_and_handles_sparse_inputs() {
        let s0: &[f64] = &[f64::NAN, 10.0, f64::INFINITY];
        let s1: &[f64] = &[4.0]; // shorter than period_count
        let line = [None, Some(f64::NAN), Some(8.0), Some(999.0)]; // extra trailing point beyond period_count

        let layout = stacked_bar_line_layout(3, &[s0, s1], &line).unwrap();
        assert_eq!(layout.columns[0].total, 4.0);
        assert_eq!(layout.columns[0].segments.len(), 1);
        assert_eq!(layout.columns[0].segments[0].series_index, 1);

        assert_eq!(layout.columns[1].total, 10.0);
        assert_eq!(layout.columns[1].segments.len(), 1);
        assert_eq!(layout.columns[1].segments[0].series_index, 0);

        assert_eq!(layout.columns[2].total, 0.0);
        assert!(layout.columns[2].segments.is_empty());
        assert_eq!(layout.max_bar_total, 10.0);

        // Only period 2's 8.0 is finite within 0..3 -> flat symmetric range around 8.0 (not 999.0).
        let lr = layout.line_range.unwrap();
        assert!(lr.min < 8.0 && 8.0 < lr.max);
        assert!(lr.max < 20.0);

        // Empty series and empty line are valid for non-zero period_count.
        let empty_bars = stacked_bar_line_layout(2, &[], &[]).unwrap();
        assert_eq!(empty_bars.columns.len(), 2);
        assert_eq!(empty_bars.max_bar_total, 0.0);
        assert_eq!(empty_bars.line_range, None);
    }

    #[test]
    fn rejects_empty_periods_negative_segments_and_overflow() {
        assert_eq!(
            stacked_bar_line_layout(0, &[], &[]),
            Err(LayoutError::EmptyInput {
                field: "period_count"
            })
        );

        let neg: &[f64] = &[5.0, -1.0];
        assert!(matches!(
            stacked_bar_line_layout(2, &[neg], &[]),
            Err(LayoutError::InvalidValue {
                field: "series_values",
                ..
            })
        ));

        let huge: &[f64] = &[1e308];
        assert_eq!(
            stacked_bar_line_layout(1, &[huge, huge], &[]),
            Err(LayoutError::NonFinite { field: "total" })
        );
    }
}

mod rank_bars_tests {
    use super::*;

    #[test]
    fn sorts_descending_and_ascending_with_missing_and_non_finite_last() {
        let values = [
            Some(3.5),
            None,
            Some(5.0),
            Some(f64::NAN),
            Some(2.5),
            Some(f64::INFINITY),
        ];

        let desc = rank_bars(&values, false);
        assert_eq!(desc.len(), 6);
        assert_eq!(
            desc[0],
            RankBar {
                index: 2,
                rank: 1,
                value: Some(5.0),
                ratio: 1.0,
            }
        );
        assert_eq!(
            desc[1],
            RankBar {
                index: 0,
                rank: 2,
                value: Some(3.5),
                ratio: 0.7,
            }
        );
        assert_eq!(
            desc[2],
            RankBar {
                index: 4,
                rank: 3,
                value: Some(2.5),
                ratio: 0.5,
            }
        );
        // Missing / non-finite sorted last in original index order, with value = None and ratio = 0.0.
        assert_eq!(
            desc[3],
            RankBar {
                index: 1,
                rank: 4,
                value: None,
                ratio: 0.0,
            }
        );
        assert_eq!(
            desc[4],
            RankBar {
                index: 3,
                rank: 5,
                value: None,
                ratio: 0.0,
            }
        );
        assert_eq!(
            desc[5],
            RankBar {
                index: 5,
                rank: 6,
                value: None,
                ratio: 0.0,
            }
        );

        let asc = rank_bars(&values, true);
        assert_eq!(asc[0].index, 4);
        assert_eq!(asc[0].rank, 1);
        assert_approx(asc[0].ratio, 0.5, 1e-12);
        assert_eq!(asc[1].index, 0);
        assert_eq!(asc[1].rank, 2);
        assert_eq!(asc[2].index, 2);
        assert_eq!(asc[2].rank, 3);
        assert_approx(asc[2].ratio, 1.0, 1e-12);
        assert_eq!(
            asc[3..].iter().map(|b| b.index).collect::<Vec<_>>(),
            vec![1, 3, 5]
        );
        assert!(asc[3..].iter().all(|b| b.value.is_none() && b.ratio == 0.0));
    }

    #[test]
    fn ties_use_competition_ranking_and_stable_index_order() {
        let values = [Some(4.0), Some(8.0), Some(8.0), Some(2.0), None];
        let ranked = rank_bars(&values, false);

        assert_eq!(
            ranked
                .iter()
                .map(|b| (b.index, b.rank, b.value))
                .collect::<Vec<_>>(),
            vec![
                (1, 1, Some(8.0)),
                (2, 1, Some(8.0)),
                (0, 3, Some(4.0)),
                (3, 4, Some(2.0)),
                (4, 5, None),
            ]
        );
        assert_approx(ranked[0].ratio, 1.0, 1e-12);
        assert_approx(ranked[1].ratio, 1.0, 1e-12);
        assert_approx(ranked[2].ratio, 0.5, 1e-12);
        assert_approx(ranked[3].ratio, 0.25, 1e-12);
        assert_eq!(ranked[4].ratio, 0.0);
    }

    #[test]
    fn negative_values_zeros_empty_and_all_missing() {
        assert_eq!(rank_bars(&[], false), Vec::<RankBar>::new());

        // Signed spread / change bars normalize against max |value|.
        let signed = [Some(-10.0), Some(5.0), Some(2.5)];
        let asc = rank_bars(&signed, true);
        assert_eq!(asc[0].index, 0);
        assert_approx(asc[0].ratio, 1.0, 1e-12);
        assert_eq!(asc[1].index, 2);
        assert_approx(asc[1].ratio, 0.25, 1e-12);
        assert_eq!(asc[2].index, 1);
        assert_approx(asc[2].ratio, 0.5, 1e-12);

        // All zeros produce 0.0 ratios and tied rank 1 without -0.0.
        let zeros = rank_bars(&[Some(-0.0), Some(0.0)], false);
        assert_eq!(zeros[0].rank, 1);
        assert_eq!(zeros[1].rank, 1);
        assert_eq!(zeros[0].ratio, 0.0);
        assert_eq!(zeros[1].ratio, 0.0);
        let z0 = zeros[0].value.unwrap();
        assert!(!(z0 == 0.0 && z0.is_sign_negative()));

        // All missing / non-finite.
        let missing = rank_bars(&[None, Some(f64::NAN)], true);
        assert_eq!(
            missing,
            vec![
                RankBar {
                    index: 0,
                    rank: 1,
                    value: None,
                    ratio: 0.0,
                },
                RankBar {
                    index: 1,
                    rank: 2,
                    value: None,
                    ratio: 0.0,
                },
            ]
        );
    }

    #[test]
    fn rating_distribution_ratios() {
        let percents = [Some(42.5), Some(30.0), Some(15.0), Some(12.5)];
        let bars = rank_bars(&percents, false);
        assert_eq!(bars.len(), 4);
        assert_approx(bars[0].ratio, 1.0, 1e-12);
        assert_approx(bars[1].ratio, 30.0 / 42.5, 1e-12);
        assert_approx(bars[2].ratio, 15.0 / 42.5, 1e-12);
        assert_approx(bars[3].ratio, 12.5 / 42.5, 1e-12);
        assert!(bars.iter().all(|b| (0.0..=1.0).contains(&b.ratio)));
    }
}
