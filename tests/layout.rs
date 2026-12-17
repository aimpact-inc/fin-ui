use std::f64::consts::{FRAC_PI_2, PI, TAU};

use fin_ui::core::layout::sankey::sankey_root_shares;
use fin_ui::core::layout::{
    CubicBezier, DonutConfig, EpsPoint, LayoutError, LinearScale, LogScale, Point, Rect,
    SankeyConfig, SankeyLinkInput, Scale, WaterfallBarKind, WaterfallStep, donut_layout,
    nice_linear_ticks, nice_log_ticks, nice_number, sankey_layout, squarify, valuation_bands,
    waterfall_from_deltas, waterfall_layout,
};

fn assert_approx(actual: f64, expected: f64, tol: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= tol,
        "expected {expected} ± {tol}, got {actual}"
    );
}

fn assert_all_finite(values: &[f64]) {
    for (i, &v) in values.iter().enumerate() {
        assert!(v.is_finite(), "value at index {i} is not finite: {v}");
    }
}

fn is_125_step(step: f64) -> bool {
    if !step.is_finite() || step <= 0.0 {
        return false;
    }
    let exp = step.log10().floor();
    let mantissa = step / 10_f64.powf(exp);
    [1.0, 2.0, 5.0, 10.0]
        .iter()
        .any(|&m| (mantissa - m).abs() <= 1e-9)
}

mod scale_tests {
    use super::*;

    #[test]
    fn linear_map_invert_roundtrip_and_reversed_axes() {
        // Screen-space inverted Y range.
        let s = LinearScale::new((0.0, 100.0), (500.0, 100.0)).unwrap();
        assert_eq!(s.map(0.0).unwrap(), 500.0);
        assert_eq!(s.map(100.0).unwrap(), 100.0);
        assert_approx(s.map(25.0).unwrap(), 400.0, 1e-12);
        assert_approx(s.invert(400.0).unwrap(), 25.0, 1e-12);
        // Extrapolation works linearly.
        assert_approx(s.map(150.0).unwrap(), -100.0, 1e-12);
        assert_approx(s.invert(-100.0).unwrap(), 150.0, 1e-12);

        // Negative and descending domain via Scale trait.
        let desc = LinearScale::new((50.0, -50.0), (0.0, 200.0)).unwrap();
        let dyn_scale: &dyn Scale = &desc;
        assert_eq!(dyn_scale.domain(), (50.0, -50.0));
        assert_eq!(dyn_scale.range(), (0.0, 200.0));
        assert_approx(dyn_scale.map(0.0).unwrap(), 100.0, 1e-12);
        assert_approx(dyn_scale.invert(150.0).unwrap(), -25.0, 1e-12);
    }

    #[test]
    fn linear_scale_rejects_degenerate_and_non_finite() {
        assert_eq!(
            LinearScale::new((5.0, 5.0), (0.0, 100.0)),
            Err(LayoutError::DegenerateSpan { field: "domain" })
        );
        assert_eq!(
            LinearScale::new((0.0, 10.0), (4.0, 4.0)),
            Err(LayoutError::DegenerateSpan { field: "range" })
        );
        assert!(matches!(
            LinearScale::new((f64::NAN, 10.0), (0.0, 1.0)),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            LinearScale::new((0.0, f64::INFINITY), (0.0, 1.0)),
            Err(LayoutError::NonFinite { .. })
        ));

        let s = LinearScale::new((0.0, 10.0), (0.0, 100.0)).unwrap();
        assert!(matches!(
            s.map(f64::NAN),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            s.invert(f64::NEG_INFINITY),
            Err(LayoutError::NonFinite { .. })
        ));
    }

    #[test]
    fn finite_domains_past_the_f64_span_have_finite_ordered_ticks() {
        // Spans that overflow f64, nice ranges and steps past f64::MAX, and loose bounds past ±f64::MAX.
        for (lo, hi, target) in [
            (-1.7e308, 1.7e308, 4),
            (1.7e308, -1.7e308, 4),
            (0.0, 1.7e308, 4),
            (1e308, 1.7e308, 4),
            (-f64::MAX, f64::MAX, 2),
        ] {
            let nice = nice_linear_ticks(lo, hi, target).unwrap();
            let case = format!("[{lo:e}, {hi:e}] / {target}: {nice:?}");
            assert_all_finite(&nice.ticks);
            assert!(nice.ticks.len() >= 3, "{case}");
            assert!(nice.min <= lo.min(hi) && nice.max >= lo.max(hi), "{case}");
            let ascending = nice.ticks.windows(2).all(|w| w[0] < w[1]);
            let descending = nice.ticks.windows(2).all(|w| w[0] > w[1]);
            assert!(if lo < hi { ascending } else { descending }, "{case}");
            assert!(is_125_step(nice.step), "{case}");
        }
    }

    #[test]
    fn linear_scale_maps_a_domain_past_the_f64_span() {
        let s = LinearScale::new((-1.7e308, 1.7e308), (200.0, 0.0)).unwrap();
        assert_eq!(s.map(-1.7e308).unwrap(), 200.0);
        assert_eq!(s.map(1.7e308).unwrap(), 0.0);
        assert_approx(s.map(0.0).unwrap(), 100.0, 1e-12);
        assert_approx(s.map(8.5e307).unwrap(), 50.0, 1e-12);
        assert_approx(s.invert(50.0).unwrap() / 8.5e307, 1.0, 1e-12);
        let ticks = s.ticks(4).unwrap();
        assert!(
            ticks.len() >= 2 && ticks.windows(2).all(|w| w[0] < w[1]),
            "{ticks:?}"
        );
        for t in ticks {
            assert!((0.0..=200.0).contains(&s.map(t).unwrap()), "{t}");
        }
    }

    #[test]
    fn heckbert_nice_number_thresholds() {
        // Round mode thresholds: 1.5, 3.0, 7.0 (Heckbert 1990).
        assert_eq!(nice_number(1.4, true).unwrap(), 1.0);
        assert_eq!(nice_number(1.5, true).unwrap(), 2.0);
        assert_eq!(nice_number(2.9, true).unwrap(), 2.0);
        assert_eq!(nice_number(3.0, true).unwrap(), 5.0);
        assert_eq!(nice_number(6.9, true).unwrap(), 5.0);
        assert_eq!(nice_number(7.0, true).unwrap(), 10.0);
        assert_eq!(nice_number(0.025, true).unwrap(), 0.02);
        assert_eq!(nice_number(350.0, true).unwrap(), 500.0);

        // Ceiling mode thresholds: 1.0, 2.0, 5.0 (Heckbert 1990).
        assert_eq!(nice_number(1.0, false).unwrap(), 1.0);
        assert_eq!(nice_number(1.01, false).unwrap(), 2.0);
        assert_eq!(nice_number(2.0, false).unwrap(), 2.0);
        assert_eq!(nice_number(2.01, false).unwrap(), 5.0);
        assert_eq!(nice_number(5.0, false).unwrap(), 5.0);
        assert_eq!(nice_number(5.01, false).unwrap(), 10.0);

        // Invalid inputs.
        assert!(matches!(
            nice_number(0.0, true),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            nice_number(-3.0, false),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            nice_number(f64::NAN, true),
            Err(LayoutError::NonFinite { .. })
        ));
    }

    #[test]
    fn heckbert_nice_linear_ticks_exact_decimals_and_bounds() {
        // Precision check: 0.3..0.7 must produce exact IEEE-754 decimal ticks, no 0.30000000000000004.
        let t = nice_linear_ticks(0.3, 0.7, 5).unwrap();
        assert_eq!(t.step, 0.1);
        assert_eq!(t.min, 0.3);
        assert_eq!(t.max, 0.7);
        assert_eq!(t.ticks, vec![0.3, 0.4, 0.5, 0.6, 0.7]);

        // Crossing zero with negative values: no -0.0 and loose bounds cover input.
        let neg = nice_linear_ticks(-13.2, 47.8, 6).unwrap();
        assert!(neg.min <= -13.2);
        assert!(neg.max >= 47.8);
        assert!(is_125_step(neg.step));
        assert!(neg.ticks.contains(&0.0));
        for &v in &neg.ticks {
            assert!(!(v == 0.0 && v.is_sign_negative()), "tick must not be -0.0");
        }
        for pair in neg.ticks.windows(2) {
            assert_approx(pair[1] - pair[0], neg.step, 1e-12);
        }

        // Reversed range produces descending ticks while min <= max.
        let rev = nice_linear_ticks(100.0, 0.0, 6).unwrap();
        assert_eq!(rev.min, 0.0);
        assert_eq!(rev.max, 100.0);
        assert_eq!(rev.step, 20.0);
        assert_eq!(rev.ticks, vec![100.0, 80.0, 60.0, 40.0, 20.0, 0.0]);
    }

    #[test]
    fn linear_scale_nice_and_in_domain_ticks() {
        let raw = LinearScale::new((3.1, 96.4), (0.0, 400.0)).unwrap();
        let niced = raw.nice(5).unwrap();
        assert!(niced.domain().0 <= 3.1);
        assert!(niced.domain().1 >= 96.4);

        let inside = raw.ticks(5).unwrap();
        assert!(!inside.is_empty());
        for &tick in &inside {
            assert!((3.1..=96.4).contains(&tick));
            let px = raw.map(tick).unwrap();
            assert!((0.0..=400.0).contains(&px));
        }

        // Narrow interval with target_ticks = 2 steps down from 0.1 to 0.05 so a tick falls inside.
        let narrow = LinearScale::new((0.31, 0.39), (0.0, 100.0)).unwrap();
        let narrow_ticks = narrow.ticks(2).unwrap();
        assert!(!narrow_ticks.is_empty());
        for &tick in &narrow_ticks {
            assert!((0.31..=0.39).contains(&tick));
        }
    }

    #[test]
    fn nice_linear_ticks_degenerate_inputs() {
        let single = nice_linear_ticks(42.0, 42.0, 5).unwrap();
        assert_eq!(single.min, 42.0);
        assert_eq!(single.max, 42.0);
        assert_eq!(single.step, 0.0);
        assert_eq!(single.ticks, vec![42.0]);

        assert!(matches!(
            nice_linear_ticks(0.0, 10.0, 0),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            nice_linear_ticks(0.0, 10.0, 1),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            nice_linear_ticks(f64::NAN, 10.0, 5),
            Err(LayoutError::NonFinite { .. })
        ));
    }

    #[test]
    fn log_scale_map_invert_and_nice() {
        let s = LogScale::new((1.0, 1000.0), (0.0, 300.0)).unwrap();
        assert_eq!(s.base(), 10.0);
        assert_eq!(s.map(1.0).unwrap(), 0.0);
        assert_approx(s.map(10.0).unwrap(), 100.0, 1e-12);
        assert_approx(s.map(100.0).unwrap(), 200.0, 1e-12);
        assert_eq!(s.map(1000.0).unwrap(), 300.0);
        assert_approx(s.invert(100.0).unwrap(), 10.0, 1e-12);
        assert_approx(s.invert(250.0).unwrap(), 10_f64.powf(2.5), 1e-10);

        // Custom base 2 with inverted screen Y range.
        let s2 = LogScale::with_base((1.0, 16.0), (400.0, 0.0), 2.0).unwrap();
        assert_approx(s2.map(4.0).unwrap(), 200.0, 1e-12);
        assert_approx(s2.invert(300.0).unwrap(), 2.0, 1e-12);

        // Nice outward snapping preserves direction.
        let raw = LogScale::new((350.0, 12.0), (0.0, 100.0)).unwrap();
        let niced = raw.nice().unwrap();
        assert_eq!(niced.domain(), (1000.0, 10.0));
    }

    #[test]
    fn log_scale_ticks_across_regimes() {
        // Multi-decade powers of 10.
        let t1 = nice_log_ticks(1.0, 1000.0, 10.0, 4).unwrap();
        assert_eq!(t1, vec![1.0, 10.0, 100.0, 1000.0]);

        // 1-2-5 log sub-ticks.
        let t2 = nice_log_ticks(1.0, 100.0, 10.0, 7).unwrap();
        assert_eq!(t2, vec![1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0]);

        // Huge decade range uses strided integer exponents.
        let t_wide = nice_log_ticks(1.0, 1e12, 10.0, 5).unwrap();
        assert!(t_wide.len() >= 3 && t_wide.len() <= 8);
        assert_all_finite(&t_wide);
        assert!(t_wide.windows(2).all(|w| w[1] > w[0]));

        // Narrow sub-decade financial price axis (e.g. $100..$120 on log scale).
        let t_narrow = nice_log_ticks(100.0, 120.0, 10.0, 5).unwrap();
        assert!(t_narrow.len() >= 3);
        assert!(t_narrow.iter().all(|&v| (100.0..=120.0).contains(&v)));
        assert!(t_narrow.windows(2).all(|w| is_125_step(w[1] - w[0])));

        // Base-2 powers.
        let t_base2 = nice_log_ticks(1.0, 64.0, 2.0, 7).unwrap();
        assert_eq!(t_base2, vec![1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0]);

        // Reversed domain and single-value degenerate input.
        let t_rev = nice_log_ticks(1000.0, 1.0, 10.0, 4).unwrap();
        assert_eq!(t_rev, vec![1000.0, 100.0, 10.0, 1.0]);
        assert_eq!(nice_log_ticks(10.0, 10.0, 10.0, 5).unwrap(), vec![10.0]);
    }

    #[test]
    fn log_scale_rejects_non_positive_and_invalid_inputs() {
        assert!(matches!(
            LogScale::new((0.0, 10.0), (0.0, 100.0)),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            LogScale::new((-1.0, 10.0), (0.0, 100.0)),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            LogScale::with_base((1.0, 10.0), (0.0, 100.0), 1.0),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            LogScale::with_base((1.0, 10.0), (0.0, 100.0), -2.0),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert_eq!(
            LogScale::new((10.0, 10.0), (0.0, 100.0)),
            Err(LayoutError::DegenerateSpan { field: "domain" })
        );

        let s = LogScale::new((1.0, 100.0), (0.0, 200.0)).unwrap();
        assert!(matches!(s.map(0.0), Err(LayoutError::InvalidValue { .. })));
        assert!(matches!(s.map(-5.0), Err(LayoutError::InvalidValue { .. })));
        assert!(matches!(
            s.map(f64::NAN),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            nice_log_ticks(-1.0, 10.0, 10.0, 5),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            nice_log_ticks(1.0, 10.0, 10.0, 1),
            Err(LayoutError::InvalidValue { .. })
        ));
    }
}

mod treemap_tests {
    use super::*;

    fn assert_valid_tiling(
        bounds: Rect,
        weights: &[f64],
        rects: &[fin_ui::core::layout::TreemapRect],
    ) {
        assert_eq!(rects.len(), weights.len());
        let total_w: f64 = weights.iter().sum();
        let mut area_sum = 0.0;

        for (i, tile) in rects.iter().enumerate() {
            assert_eq!(tile.index, i);
            assert_eq!(tile.value, weights[i]);
            let r = tile.rect;
            assert!(
                r.x.is_finite() && r.y.is_finite() && r.width.is_finite() && r.height.is_finite()
            );
            assert!(r.width >= 0.0 && r.height >= 0.0);
            assert!(r.x >= bounds.x - 1e-9, "left out of bounds: {:?}", r);
            assert!(r.y >= bounds.y - 1e-9, "top out of bounds: {:?}", r);
            assert!(
                r.right() <= bounds.right() + 1e-9,
                "right out of bounds: {:?}",
                r
            );
            assert!(
                r.bottom() <= bounds.bottom() + 1e-9,
                "bottom out of bounds: {:?}",
                r
            );

            let expected_area = bounds.area() * (weights[i] / total_w);
            assert_approx(r.area(), expected_area, 1e-7 * bounds.area().max(1.0));
            area_sum += r.area();
        }
        assert_approx(area_sum, bounds.area(), 1e-7 * bounds.area().max(1.0));

        // Pairwise non-overlap check.
        for i in 0..rects.len() {
            let a = rects[i].rect;
            for tile_b in rects.iter().skip(i + 1) {
                let b = tile_b.rect;
                let ox = (a.right().min(b.right()) - a.x.max(b.x)).max(0.0);
                let oy = (a.bottom().min(b.bottom()) - a.y.max(b.y)).max(0.0);
                assert!(
                    ox * oy <= 1e-9 * bounds.area().max(1.0),
                    "overlapping rects {i} and {}: {a:?} vs {b:?}",
                    tile_b.index
                );
            }
        }
    }

    #[test]
    fn bruls_2000_reference_layout() {
        // Classic 6x4 example from Bruls, Huizing, van Wijk (2000), Fig. 4.
        let bounds = Rect::new(0.0, 0.0, 6.0, 4.0);
        let weights = [6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0];
        let tiles = squarify(&weights, bounds).unwrap();
        assert_valid_tiling(bounds, &weights, &tiles);

        // First strip lays out the two 6-area items vertically in the left 3x4 half.
        assert_eq!(tiles[0].rect, Rect::new(0.0, 0.0, 3.0, 2.0));
        assert_eq!(tiles[1].rect, Rect::new(0.0, 2.0, 3.0, 2.0));
        // Second strip lays out 4 and 3 horizontally across the top of the remaining 3x4 box.
        assert_approx(tiles[2].rect.x, 3.0, 1e-12);
        assert_approx(tiles[2].rect.y, 0.0, 1e-12);
        assert_approx(tiles[2].rect.height, 7.0 / 3.0, 1e-12);
        assert_approx(tiles[2].rect.width, 12.0 / 7.0, 1e-12);
        assert_approx(tiles[3].rect.height, 7.0 / 3.0, 1e-12);
        assert_approx(tiles[3].rect.width, 9.0 / 7.0, 1e-12);
    }

    #[test]
    fn unsorted_non_origin_with_zero_weight_item() {
        let bounds = Rect::new(15.0, 25.0, 320.0, 180.0);
        let weights = [1.0, 25.0, 8.0, 0.0, 14.0, 3.5];
        let tiles = squarify(&weights, bounds).unwrap();
        assert_valid_tiling(bounds, &weights, &tiles);
        assert_eq!(tiles[3].rect.area(), 0.0);
    }

    #[test]
    fn single_item_fills_bounds() {
        let bounds = Rect::new(10.0, 20.0, 200.0, 100.0);
        let tiles = squarify(&[42.0], bounds).unwrap();
        assert_eq!(tiles.len(), 1);
        assert_eq!(tiles[0].rect, bounds);
    }

    #[test]
    fn treemap_rejects_degenerate_and_invalid_inputs() {
        let bounds = Rect::new(0.0, 0.0, 100.0, 100.0);
        assert_eq!(
            squarify(&[], bounds),
            Err(LayoutError::EmptyInput { field: "weights" })
        );
        assert_eq!(
            squarify(&[0.0, 0.0, 0.0], bounds),
            Err(LayoutError::ZeroTotal { field: "weights" })
        );
        assert!(matches!(
            squarify(&[10.0, -2.0], bounds),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            squarify(&[10.0, f64::NAN], bounds),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            squarify(&[1e308, 1e308], bounds),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            squarify(&[10.0], Rect::new(0.0, 0.0, 0.0, 100.0)),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            squarify(&[10.0], Rect::new(0.0, 0.0, 100.0, -10.0)),
            Err(LayoutError::InvalidValue { .. })
        ));
    }
}

mod sankey_tests {
    use super::*;

    fn assert_sankey_invariants(
        layout: &fin_ui::core::layout::SankeyLayout,
        config: &SankeyConfig,
    ) {
        // Every node stays inside bounds and has uniform value-to-height ratio.
        let mut ky: Option<f64> = None;
        for (i, node) in layout.nodes.iter().enumerate() {
            assert_eq!(node.index, i);
            assert!(node.rect.x >= config.bounds.x - 1e-9);
            assert!(node.rect.y >= config.bounds.y - 1e-9);
            assert!(node.rect.right() <= config.bounds.right() + 1e-9);
            assert!(node.rect.bottom() <= config.bounds.bottom() + 1e-9);
            assert_approx(node.rect.width, config.node_width, 1e-12);
            if node.value > 0.0 {
                let ratio = node.rect.height / node.value;
                if let Some(expected_ky) = ky {
                    assert_approx(ratio, expected_ky, 1e-9);
                } else {
                    ky = Some(ratio);
                }
            }
        }

        // Within each column, nodes do not overlap and respect node_padding.
        for col in 0..layout.column_count {
            let mut col_nodes: Vec<_> = layout.nodes.iter().filter(|n| n.column == col).collect();
            col_nodes.sort_by(|a, b| a.rect.y.total_cmp(&b.rect.y));
            for pair in col_nodes.windows(2) {
                let gap = pair[1].rect.y - pair[0].rect.bottom();
                assert!(
                    gap >= config.node_padding - 1e-9,
                    "column {col} gap {gap} < padding {}",
                    config.node_padding
                );
            }
        }

        // Every link ribbon attaches inside source/target vertical spans and has constant thickness.
        for (i, link) in layout.links.iter().enumerate() {
            assert_eq!(link.index, i);
            let src = layout.nodes[link.source];
            let dst = layout.nodes[link.target];
            assert!(dst.column > src.column);

            assert_approx(link.top.p0.x, src.rect.right(), 1e-9);
            assert_approx(link.bottom.p0.x, src.rect.right(), 1e-9);
            assert_approx(link.top.p3.x, dst.rect.x, 1e-9);
            assert_approx(link.bottom.p3.x, dst.rect.x, 1e-9);

            // Horizontal tangents at both ends.
            assert_eq!(link.top.p1.y, link.top.p0.y);
            assert_eq!(link.top.p2.y, link.top.p3.y);
            assert_eq!(link.bottom.p1.y, link.bottom.p0.y);
            assert_eq!(link.bottom.p2.y, link.bottom.p3.y);

            // Attachment stays inside source and target node faces.
            assert!(link.top.p0.y >= src.rect.y - 1e-9);
            assert!(link.bottom.p0.y <= src.rect.bottom() + 1e-9);
            assert!(link.top.p3.y >= dst.rect.y - 1e-9);
            assert!(link.bottom.p3.y <= dst.rect.bottom() + 1e-9);

            // Constant vertical thickness at any t in [0, 1].
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let pt_top = link.top.eval(t);
                let pt_bot = link.bottom.eval(t);
                assert_approx(pt_top.x, pt_bot.x, 1e-9);
                assert_approx(pt_bot.y - pt_top.y, link.thickness, 1e-9);
            }
        }
    }

    #[test]
    fn longest_path_columns_and_bezier_ribbons() {
        // 0 -> 1 -> 2 -> 3 with skip edge 0 -> 2 and 1 -> 3.
        let links = [
            SankeyLinkInput {
                source: 0,
                target: 1,
                value: 60.0,
            },
            SankeyLinkInput {
                source: 0,
                target: 2,
                value: 40.0,
            },
            SankeyLinkInput {
                source: 1,
                target: 2,
                value: 30.0,
            },
            SankeyLinkInput {
                source: 1,
                target: 3,
                value: 30.0,
            },
            SankeyLinkInput {
                source: 2,
                target: 3,
                value: 70.0,
            },
        ];
        let config = SankeyConfig::new(Rect::new(10.0, 20.0, 600.0, 300.0), 20.0, 12.0);
        let layout = sankey_layout(4, &links, &config).unwrap();

        assert_eq!(layout.column_count, 4);
        assert_eq!(layout.nodes[0].column, 0);
        assert_eq!(layout.nodes[1].column, 1);
        assert_eq!(layout.nodes[2].column, 2);
        assert_eq!(layout.nodes[3].column, 3);
        assert_sankey_invariants(&layout, &config);
    }

    #[test]
    fn crossing_reduction_uncrosses_bipartite_and_orders_node_links() {
        // Deliberately crossed bipartite edges: 0 -> 3 and 1 -> 2.
        let crossed = [
            SankeyLinkInput {
                source: 0,
                target: 3,
                value: 10.0,
            },
            SankeyLinkInput {
                source: 1,
                target: 2,
                value: 10.0,
            },
        ];
        let config = SankeyConfig::new(Rect::new(0.0, 0.0, 400.0, 200.0), 20.0, 20.0);
        let layout = sankey_layout(4, &crossed, &config).unwrap();
        assert_sankey_invariants(&layout, &config);
        // Node 0 and node 3 should share the same vertical order relative to node 1 and node 2.
        let order_col0 = layout.nodes[0].rect.y < layout.nodes[1].rect.y;
        let order_col1 = layout.nodes[3].rect.y < layout.nodes[2].rect.y;
        assert_eq!(
            order_col0, order_col1,
            "barycenter sweep should eliminate crossing"
        );

        // Fan-in / fan-out node with links supplied in inverted order.
        // Col 0: 0, 1 -> Col 1: 2 -> Col 2: 3, 4.
        let fan = [
            SankeyLinkInput {
                source: 1,
                target: 2,
                value: 10.0,
            },
            SankeyLinkInput {
                source: 0,
                target: 2,
                value: 10.0,
            },
            SankeyLinkInput {
                source: 2,
                target: 4,
                value: 15.0,
            },
            SankeyLinkInput {
                source: 2,
                target: 3,
                value: 5.0,
            },
        ];
        let fan_layout = sankey_layout(5, &fan, &config).unwrap();
        assert_sankey_invariants(&fan_layout, &config);

        // Outgoing links from node 2 must be ordered by target y (higher target gets smaller p0.y).
        let link_to_4 = fan_layout.links[2];
        let link_to_3 = fan_layout.links[3];
        let y3 = fan_layout.nodes[3].rect.center().y;
        let y4 = fan_layout.nodes[4].rect.center().y;
        assert_eq!(y3 < y4, link_to_3.top.p0.y < link_to_4.top.p0.y);

        // Incoming links to node 2 must be ordered by source y.
        let link_from_1 = fan_layout.links[0];
        let link_from_0 = fan_layout.links[1];
        let y0 = fan_layout.nodes[0].rect.center().y;
        let y1 = fan_layout.nodes[1].rect.center().y;
        assert_eq!(y0 < y1, link_from_0.top.p3.y < link_from_1.top.p3.y);
    }

    #[test]
    fn sankey_root_shares_use_the_combined_value_of_the_nodes_no_link_enters() {
        let link = |source, target, value| SankeyLinkInput {
            source,
            target,
            value,
        };
        let config = SankeyConfig::new(Rect::new(0.0, 0.0, 200.0, 100.0), 10.0, 8.0);

        // One root: it reads 100%, and shares round to one decimal.
        let single = sankey_layout(3, &[link(0, 1, 1.0), link(0, 2, 2.0)], &config).unwrap();
        assert_eq!(sankey_root_shares(&single), [100.0, 33.3, 66.7]);

        // Two roots: the denominator is their sum, so they read 75% and 25%.
        let multi = sankey_layout(3, &[link(0, 2, 30.0), link(1, 2, 10.0)], &config).unwrap();
        assert_eq!(sankey_root_shares(&multi), [75.0, 25.0, 100.0]);
    }

    #[test]
    fn sankey_single_link_and_zero_value_link() {
        let config = SankeyConfig::new(Rect::new(0.0, 0.0, 200.0, 100.0), 10.0, 8.0);
        let single = [SankeyLinkInput {
            source: 0,
            target: 1,
            value: 50.0,
        }];
        let layout = sankey_layout(2, &single, &config).unwrap();
        assert_eq!(layout.column_count, 2);
        assert_approx(layout.nodes[0].rect.height, 100.0, 1e-12);
        assert_approx(layout.nodes[1].rect.height, 100.0, 1e-12);
        assert_sankey_invariants(&layout, &config);

        // Mixed positive and zero-value link produces finite geometry without NaN.
        let mixed = [
            SankeyLinkInput {
                source: 0,
                target: 1,
                value: 50.0,
            },
            SankeyLinkInput {
                source: 0,
                target: 2,
                value: 0.0,
            },
        ];
        let mixed_layout = sankey_layout(3, &mixed, &config).unwrap();
        assert_sankey_invariants(&mixed_layout, &config);
        assert_eq!(mixed_layout.links[1].thickness, 0.0);
    }

    #[test]
    fn sankey_rejects_degenerate_cycles_and_invalid_inputs() {
        let config = SankeyConfig::new(Rect::new(0.0, 0.0, 200.0, 100.0), 10.0, 8.0);

        assert_eq!(
            sankey_layout(0, &[], &config),
            Err(LayoutError::EmptyInput { field: "nodes" })
        );
        assert_eq!(
            sankey_layout(1, &[], &config),
            Err(LayoutError::EmptyInput { field: "links" })
        );
        assert_eq!(
            sankey_layout(
                2,
                &[SankeyLinkInput {
                    source: 0,
                    target: 1,
                    value: 0.0
                }],
                &config
            ),
            Err(LayoutError::ZeroTotal { field: "links" })
        );
        assert!(matches!(
            sankey_layout(
                2,
                &[SankeyLinkInput {
                    source: 0,
                    target: 1,
                    value: -5.0
                }],
                &config
            ),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            sankey_layout(
                2,
                &[SankeyLinkInput {
                    source: 0,
                    target: 0,
                    value: 5.0
                }],
                &config
            ),
            Err(LayoutError::InvalidGraph { .. })
        ));
        assert!(matches!(
            sankey_layout(
                2,
                &[SankeyLinkInput {
                    source: 0,
                    target: 5,
                    value: 5.0
                }],
                &config
            ),
            Err(LayoutError::InvalidGraph { .. })
        ));
        // Cycle: 0 -> 1 -> 2 -> 0.
        let cycle = [
            SankeyLinkInput {
                source: 0,
                target: 1,
                value: 5.0,
            },
            SankeyLinkInput {
                source: 1,
                target: 2,
                value: 5.0,
            },
            SankeyLinkInput {
                source: 2,
                target: 0,
                value: 5.0,
            },
        ];
        assert!(matches!(
            sankey_layout(3, &cycle, &config),
            Err(LayoutError::InvalidGraph { .. })
        ));
        // Excessive node padding.
        let bad_pad = SankeyConfig::new(Rect::new(0.0, 0.0, 200.0, 10.0), 10.0, 20.0);
        let two_targets = [
            SankeyLinkInput {
                source: 0,
                target: 1,
                value: 5.0,
            },
            SankeyLinkInput {
                source: 0,
                target: 2,
                value: 5.0,
            },
        ];
        assert!(matches!(
            sankey_layout(3, &two_targets, &bad_pad),
            Err(LayoutError::InvalidValue { .. })
        ));
        // Excessive node width for columns.
        let bad_width = SankeyConfig::new(Rect::new(0.0, 0.0, 30.0, 100.0), 20.0, 4.0);
        assert!(matches!(
            sankey_layout(
                2,
                &[SankeyLinkInput {
                    source: 0,
                    target: 1,
                    value: 5.0
                }],
                &bad_width
            ),
            Err(LayoutError::InvalidValue { .. })
        ));
    }

    #[test]
    fn cubic_bezier_eval_endpoints_and_midpoint() {
        let curve = CubicBezier::new(
            Point::new(0.0, 0.0),
            Point::new(50.0, 0.0),
            Point::new(50.0, 100.0),
            Point::new(100.0, 100.0),
        );
        assert_eq!(curve.eval(0.0), Point::new(0.0, 0.0));
        assert_eq!(curve.eval(1.0), Point::new(100.0, 100.0));
        assert_eq!(curve.eval(0.5), Point::new(50.0, 50.0));
    }
}

mod waterfall_tests {
    use super::*;

    #[test]
    fn waterfall_bridge_with_start_deltas_subtotal_and_end() {
        let steps = [
            WaterfallStep::Start(100.0),
            WaterfallStep::Delta(40.0),
            WaterfallStep::Delta(-15.0),
            WaterfallStep::Subtotal,
            WaterfallStep::Delta(-30.0),
            WaterfallStep::Delta(0.0),
            WaterfallStep::End,
        ];
        let wf = waterfall_layout(&steps).unwrap();
        assert_eq!(wf.bars.len(), 7);
        assert_eq!(wf.final_total, 95.0);
        assert_eq!(wf.min_value, 0.0);
        assert_eq!(wf.max_value, 140.0);

        assert_eq!(wf.bars[0].kind, WaterfallBarKind::Start);
        assert_eq!((wf.bars[0].bottom, wf.bars[0].top), (0.0, 100.0));

        assert_eq!(wf.bars[1].kind, WaterfallBarKind::Up);
        assert_eq!((wf.bars[1].start, wf.bars[1].end), (100.0, 140.0));

        assert_eq!(wf.bars[2].kind, WaterfallBarKind::Down);
        assert_eq!((wf.bars[2].bottom, wf.bars[2].top), (125.0, 140.0));

        assert_eq!(wf.bars[3].kind, WaterfallBarKind::Subtotal);
        assert_eq!((wf.bars[3].bottom, wf.bars[3].top), (0.0, 125.0));

        assert_eq!(wf.bars[4].kind, WaterfallBarKind::Down);
        assert_eq!((wf.bars[4].bottom, wf.bars[4].top), (95.0, 125.0));

        assert_eq!(wf.bars[5].kind, WaterfallBarKind::Flat);
        assert_eq!((wf.bars[5].bottom, wf.bars[5].top), (95.0, 95.0));

        assert_eq!(wf.bars[6].kind, WaterfallBarKind::End);
        assert_eq!((wf.bars[6].bottom, wf.bars[6].top), (0.0, 95.0));

        // Convenience helper matches explicit [Start, Delta..., End].
        let helper = waterfall_from_deltas(100.0, &[40.0, -15.0, -30.0]).unwrap();
        assert_eq!(helper.bars.len(), 5);
        assert_eq!(helper.final_total, 95.0);
    }

    #[test]
    fn waterfall_negative_and_zero_crossing() {
        let wf = waterfall_from_deltas(10.0, &[-25.0, 5.0]).unwrap();
        assert_eq!(wf.bars[1].kind, WaterfallBarKind::Down);
        assert_eq!((wf.bars[1].start, wf.bars[1].end), (10.0, -15.0));
        assert_eq!((wf.bars[1].bottom, wf.bars[1].top), (-15.0, 10.0));

        assert_eq!(wf.bars[2].kind, WaterfallBarKind::Up);
        assert_eq!((wf.bars[2].bottom, wf.bars[2].top), (-15.0, -10.0));

        assert_eq!(wf.bars[3].kind, WaterfallBarKind::End);
        assert_eq!((wf.bars[3].bottom, wf.bars[3].top), (-10.0, 0.0));
        assert_eq!(wf.min_value, -15.0);
        assert_eq!(wf.max_value, 10.0);
        assert_eq!(wf.final_total, -10.0);
    }

    #[test]
    fn waterfall_single_item_and_zero_total() {
        let single = waterfall_layout(&[WaterfallStep::Start(42.0)]).unwrap();
        assert_eq!(single.bars.len(), 1);
        assert_eq!(single.final_total, 42.0);

        let all_zero = waterfall_from_deltas(0.0, &[0.0]).unwrap();
        assert_eq!(all_zero.final_total, 0.0);
        assert_eq!((all_zero.min_value, all_zero.max_value), (0.0, 0.0));

        let net_zero = waterfall_from_deltas(10.0, &[-10.0]).unwrap();
        assert_eq!(net_zero.final_total, 0.0);
        assert!(!net_zero.final_total.is_sign_negative());
    }

    #[test]
    fn waterfall_rejects_invalid_inputs() {
        assert_eq!(
            waterfall_layout(&[]),
            Err(LayoutError::EmptyInput { field: "steps" })
        );
        assert!(matches!(
            waterfall_layout(&[WaterfallStep::Delta(5.0), WaterfallStep::Start(1.0)]),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            waterfall_layout(&[WaterfallStep::End, WaterfallStep::Delta(1.0)]),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            waterfall_from_deltas(f64::NAN, &[1.0]),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            waterfall_from_deltas(f64::MAX, &[f64::MAX]),
            Err(LayoutError::NonFinite { .. })
        ));
    }
}

mod donut_tests {
    use super::*;

    #[test]
    fn donut_arcs_without_and_with_gap() {
        // Without gap, starting at 12 o'clock (-pi/2).
        let no_gap = donut_layout(&[25.0, 25.0, 50.0], DonutConfig::default()).unwrap();
        assert_eq!(no_gap.len(), 3);
        assert_approx(no_gap[0].start_angle, -FRAC_PI_2, 1e-12);
        assert_approx(no_gap[0].sweep(), FRAC_PI_2, 1e-12);
        assert_approx(no_gap[1].sweep(), FRAC_PI_2, 1e-12);
        assert_approx(no_gap[2].sweep(), PI, 1e-12);
        assert_approx(no_gap[2].end_angle - no_gap[0].start_angle, TAU, 1e-12);

        // With gap = 0.1 rad between every adjacent slice including wrap-around.
        let gap = 0.1;
        let with_gap = donut_layout(&[25.0, 25.0, 50.0], DonutConfig::new(0.0, gap)).unwrap();
        assert_approx(with_gap[0].start_angle, 0.0, 1e-12);
        assert_approx(with_gap[1].start_angle - with_gap[0].end_angle, gap, 1e-12);
        assert_approx(with_gap[2].start_angle - with_gap[1].end_angle, gap, 1e-12);
        let wrap_gap = (with_gap[0].start_angle + TAU) - with_gap[2].end_angle;
        assert_approx(wrap_gap, gap, 1e-12);

        // Relative sweeps preserve exact value ratios (1:1:2).
        assert_approx(with_gap[0].sweep(), with_gap[1].sweep(), 1e-12);
        assert_approx(with_gap[2].sweep(), 2.0 * with_gap[0].sweep(), 1e-12);
        let total_sweep: f64 = with_gap
            .iter()
            .map(fin_ui::core::layout::DonutSlice::sweep)
            .sum();
        assert_approx(total_sweep + 3.0 * gap, TAU, 1e-12);
    }

    #[test]
    fn donut_single_item_tiny_slice_and_zero_slice() {
        // Single positive slice spans the full 2*pi even when gap_angle > 0.
        let single = donut_layout(&[42.0], DonutConfig::new(0.0, 0.3)).unwrap();
        assert_eq!(single.len(), 1);
        assert_approx(single[0].sweep(), TAU, 1e-12);
        assert_eq!(single[0].fraction, 1.0);

        // Tiny slice alongside huge slice with gap never collapses negative.
        let skewed = donut_layout(&[10_000.0, 1.0], DonutConfig::new(0.0, 0.2)).unwrap();
        assert!(skewed[1].sweep() > 0.0);
        assert_approx(skewed[0].sweep() / skewed[1].sweep(), 10_000.0, 1e-6);

        // Zero-value slice emits zero sweep and adds no extra gap between positive slices.
        let with_zero = donut_layout(&[50.0, 0.0, 50.0], DonutConfig::new(0.0, 0.2)).unwrap();
        assert_eq!(with_zero[1].sweep(), 0.0);
        assert_eq!(with_zero[1].fraction, 0.0);
        assert_approx(
            with_zero[2].start_angle - with_zero[0].end_angle,
            0.2,
            1e-12,
        );
    }

    #[test]
    fn donut_rejects_degenerate_and_invalid_inputs() {
        let cfg = DonutConfig::default();
        assert_eq!(
            donut_layout(&[], cfg),
            Err(LayoutError::EmptyInput { field: "values" })
        );
        assert_eq!(
            donut_layout(&[0.0, 0.0], cfg),
            Err(LayoutError::ZeroTotal { field: "values" })
        );
        assert!(matches!(
            donut_layout(&[10.0, -1.0], cfg),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            donut_layout(&[10.0, 10.0], DonutConfig::new(0.0, -0.1)),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            donut_layout(&[10.0, 10.0], DonutConfig::new(0.0, PI)),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            donut_layout(&[f64::NAN], cfg),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            donut_layout(&[10.0], DonutConfig::new(f64::INFINITY, 0.0)),
            Err(LayoutError::NonFinite { .. })
        ));
    }
}

mod valuation_band_tests {
    use super::*;

    #[test]
    fn pe_band_lines_and_bounds() {
        let series = [
            EpsPoint::new(0.0, 2.0),
            EpsPoint::new(1.0, 2.5),
            EpsPoint::new(2.0, 3.0),
        ];
        let multiples = [10.0, 15.0, 20.0];
        let layout = valuation_bands(&series, &multiples).unwrap();

        assert_eq!(layout.bands.len(), 3);
        assert_eq!(layout.min_price, 20.0);
        assert_eq!(layout.max_price, 60.0);

        assert_eq!(layout.bands[0].multiple, 10.0);
        assert_eq!(
            layout.bands[0].points,
            vec![
                Point::new(0.0, 20.0),
                Point::new(1.0, 25.0),
                Point::new(2.0, 30.0),
            ]
        );
        assert_eq!(layout.bands[1].multiple, 15.0);
        assert_eq!(
            layout.bands[1].points,
            vec![
                Point::new(0.0, 30.0),
                Point::new(1.0, 37.5),
                Point::new(2.0, 45.0),
            ]
        );
        assert_eq!(layout.bands[2].multiple, 20.0);
        assert_eq!(
            layout.bands[2].points,
            vec![
                Point::new(0.0, 40.0),
                Point::new(1.0, 50.0),
                Point::new(2.0, 60.0),
            ]
        );
    }

    #[test]
    fn pe_band_single_item_and_zero_eps() {
        let single = valuation_bands(&[EpsPoint::new(10.0, 4.0)], &[12.5]).unwrap();
        assert_eq!(single.bands.len(), 1);
        assert_eq!(single.bands[0].points, vec![Point::new(10.0, 50.0)]);
        assert_eq!((single.min_price, single.max_price), (50.0, 50.0));

        let zeros = valuation_bands(
            &[EpsPoint::new(0.0, 0.0), EpsPoint::new(1.0, 0.0)],
            &[10.0, 20.0],
        )
        .unwrap();
        assert_eq!((zeros.min_price, zeros.max_price), (0.0, 0.0));
        assert!(
            zeros
                .bands
                .iter()
                .all(|b| b.points.iter().all(|p| p.y == 0.0))
        );
    }

    #[test]
    fn pe_band_rejects_degenerate_and_invalid_inputs() {
        let ok_series = [EpsPoint::new(0.0, 2.0)];
        assert_eq!(
            valuation_bands(&[], &[10.0]),
            Err(LayoutError::EmptyInput { field: "series" })
        );
        assert_eq!(
            valuation_bands(&ok_series, &[]),
            Err(LayoutError::EmptyInput { field: "multiples" })
        );
        assert!(matches!(
            valuation_bands(&[EpsPoint::new(0.0, -1.0)], &[10.0]),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            valuation_bands(&ok_series, &[0.0]),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            valuation_bands(&ok_series, &[-15.0]),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            valuation_bands(&[EpsPoint::new(2.0, 1.0), EpsPoint::new(1.0, 2.0)], &[10.0]),
            Err(LayoutError::InvalidValue { .. })
        ));
        assert!(matches!(
            valuation_bands(&[EpsPoint::new(0.0, f64::NAN)], &[10.0]),
            Err(LayoutError::NonFinite { .. })
        ));
        assert!(matches!(
            valuation_bands(&[EpsPoint::new(0.0, 1e300)], &[1e20]),
            Err(LayoutError::NonFinite { .. })
        ));
    }
}

mod heatmap_tests {
    use super::*;
    use fin_ui::core::funding::RateBasis;
    use fin_ui::core::layout::{
        HEAT_LEVELS, HeatGrid, HeatInk, HeatScale, HeatShade, HeatSide, VenueFunding, blend,
        contrast_ratio, correlation_grid, funding_grid, ink_on, row_extremes, row_spread,
    };
    use fin_ui::core::stats::{Date, ReturnSeries, correlation_matrix};

    fn venue(rate_percent: f64, interval_hours: u16) -> Option<VenueFunding> {
        Some(VenueFunding {
            rate_percent,
            interval_hours,
        })
    }

    fn funding(
        rates: &[Vec<Option<VenueFunding>>],
        basis: RateBasis,
    ) -> Result<HeatGrid, LayoutError> {
        let columns = (0..rates[0].len()).map(|i| format!("v{i}")).collect();
        funding_grid(labels(&["BTC"]), columns, rates, basis)
    }

    #[test]
    fn funding_grid_restates_every_interval_on_one_basis() {
        // The same carry settled every 8, 4 and 1 hours.
        let row = vec![venue(0.01, 8), venue(0.005, 4), venue(0.00125, 1)];
        let annual = funding(std::slice::from_ref(&row), RateBasis::Annualized).unwrap();
        assert_eq!(annual.values()[0], [Some(10.95); 3]);
        let per_8h = funding(&[row], RateBasis::Per8h).unwrap();
        assert_eq!(per_8h.values()[0], [Some(0.01); 3]);
        // Kept to the places the basis is read at, so the spread is the difference of the shown rates:
        // 0.0137 × 1,095 = 15.0015 -> 15.0; −0.0042 × 1,095 = −4.599 -> −4.6.
        let wide = funding(
            &[vec![venue(0.0137, 8), venue(-0.0042, 8)]],
            RateBasis::Annualized,
        )
        .unwrap();
        assert_eq!(wide.values()[0], [Some(15.0), Some(-4.6)]);
        assert_eq!(row_spread(&wide.values()[0]), Some(19.6));
    }

    #[test]
    fn funding_grid_keeps_a_missing_venue_missing() {
        let g = funding(&[vec![venue(0.01, 8), None]], RateBasis::Annualized).unwrap();
        assert_eq!(g.values()[0], [Some(10.95), None]);
    }

    #[test]
    fn funding_grid_rejects_an_interval_of_zero_hours() {
        assert!(matches!(
            funding(&[vec![venue(0.01, 0)]], RateBasis::Annualized),
            Err(LayoutError::InvalidValue {
                field: "interval_hours",
                ..
            })
        ));
    }

    #[test]
    fn funding_grid_rejects_a_rate_that_is_not_finite() {
        assert!(matches!(
            funding(&[vec![venue(f64::NAN, 8)]], RateBasis::Per8h),
            Err(LayoutError::NonFinite {
                field: "rate_percent"
            })
        ));
    }

    fn labels(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    fn grid(values: Vec<Vec<Option<f64>>>) -> HeatGrid {
        let rows = (0..values.len()).map(|i| format!("r{i}")).collect();
        let columns = (0..values[0].len()).map(|i| format!("c{i}")).collect();
        HeatGrid::new(rows, columns, values).unwrap()
    }

    fn shade(side: HeatSide, level: u8) -> HeatShade {
        HeatShade { side, level }
    }

    #[test]
    fn diverging_scale_is_symmetric_around_its_center_and_clamps() {
        // The half-span is the farthest value's distance from the center: |-0.8 - 0.2| = 1.0.
        let g = grid(vec![vec![Some(-0.8), Some(0.25), Some(1.0)]]);
        let s = HeatScale::diverging(&g, 0.2, None).unwrap();
        assert_eq!(
            s,
            HeatScale::Diverging {
                center: 0.2,
                extent: 1.0
            }
        );
        assert_eq!(s.shade(0.9), shade(HeatSide::High, 3));
        assert_eq!(s.shade(-0.5), shade(HeatSide::Low, 3));
        // Within the first step of the center: no fill.
        assert_eq!(s.shade(0.25).level, 0);
        assert_eq!(s.shade(-0.8), shade(HeatSide::Low, HEAT_LEVELS));

        // A fixed extent clamps values beyond it to the strongest shade.
        let fixed = HeatScale::diverging(&g, 0.0, Some(0.5)).unwrap();
        assert_eq!(fixed.position(3.0), 1.0);
        assert_eq!(fixed.position(-3.0), -1.0);
        assert_eq!(fixed.shade(3.0), shade(HeatSide::High, HEAT_LEVELS));
        assert_eq!(fixed.shade(-3.0), shade(HeatSide::Low, HEAT_LEVELS));

        // Swatches run low to high through an unfilled center, and the ends sit an extent either side of it.
        let legend = fixed.legend();
        assert_eq!(legend.len(), 2 * usize::from(HEAT_LEVELS) + 1);
        assert_eq!(legend[0], shade(HeatSide::Low, HEAT_LEVELS));
        assert_eq!(legend[usize::from(HEAT_LEVELS)].level, 0);
        assert_eq!(legend.last(), Some(&shade(HeatSide::High, HEAT_LEVELS)));
        assert_eq!(fixed.legend_values(), vec![-0.5, 0.0, 0.5]);
        assert_eq!(legend[0].alpha(), legend.last().unwrap().alpha());
        assert_eq!(legend[usize::from(HEAT_LEVELS)].alpha(), 0.0);

        assert!(matches!(
            HeatScale::diverging(&g, 0.0, Some(0.0)),
            Err(LayoutError::InvalidValue {
                field: "extent",
                ..
            })
        ));
        assert_eq!(
            HeatScale::diverging(&grid(vec![vec![Some(0.0), Some(0.0)]]), 0.0, None),
            Err(LayoutError::DegenerateSpan { field: "values" })
        );
    }

    #[test]
    fn sequential_scale_shades_every_value_from_least_to_greatest() {
        let g = grid(vec![
            vec![Some(10.0), Some(20.0)],
            vec![Some(30.0), Some(50.0)],
        ]);
        let s = HeatScale::sequential(&g).unwrap();
        assert_eq!(
            s,
            HeatScale::Sequential {
                min: 10.0,
                max: 50.0
            }
        );
        assert_eq!(s.position(30.0), 0.5);
        // The least value still has a fill, so it never reads as a missing cell.
        assert_eq!(s.shade(10.0), shade(HeatSide::High, 1));
        assert_eq!(s.shade(30.0), shade(HeatSide::High, 3));
        assert_eq!(s.shade(50.0), shade(HeatSide::High, HEAT_LEVELS));
        assert_eq!(s.legend().len(), usize::from(HEAT_LEVELS));
        assert_eq!(s.legend_values(), vec![10.0, 50.0]);
        assert_eq!(
            HeatScale::sequential(&grid(vec![vec![Some(4.0), Some(4.0)]])),
            Err(LayoutError::DegenerateSpan { field: "values" })
        );
    }

    #[test]
    fn row_extremes_ring_every_tie_and_none_in_a_flat_row() {
        let got = row_extremes(&[Some(2.0), Some(-1.0), Some(2.0), Some(-1.0), Some(0.5)]);
        assert_eq!(got.max, vec![0, 2]);
        assert_eq!(got.min, vec![1, 3]);
        let flat = row_extremes(&[Some(3.0), Some(3.0)]);
        assert!(flat.max.is_empty() && flat.min.is_empty());
    }

    #[test]
    fn row_spread_keeps_its_operands_precision_and_needs_two_values() {
        assert_eq!(
            row_spread(&[Some(0.0125), Some(-0.01), Some(0.003)]),
            Some(0.0225)
        );
        assert_eq!(row_spread(&[Some(0.1), Some(0.3)]), Some(0.2));
        assert_eq!(row_spread(&[Some(0.0125), None]), None);
    }

    #[test]
    fn missing_cells_take_no_part() {
        let g = grid(vec![
            vec![Some(1.0), None, Some(-3.0)],
            vec![None, None, Some(2.0)],
        ]);
        assert_eq!(g.present().collect::<Vec<_>>(), vec![1.0, -3.0, 2.0]);
        assert_eq!(
            HeatScale::sequential(&g),
            Ok(HeatScale::Sequential {
                min: -3.0,
                max: 2.0
            })
        );
        let extremes = row_extremes(&g.values()[0]);
        assert_eq!((extremes.max, extremes.min), (vec![0], vec![2]));
        assert_eq!(row_spread(&g.values()[1]), None);
        assert_eq!(
            HeatScale::diverging(&grid(vec![vec![None, None]]), 0.0, None),
            Err(LayoutError::EmptyInput { field: "values" })
        );
        // A present value must be finite, and the grid rectangular.
        assert_eq!(
            HeatGrid::new(labels(&["a"]), labels(&["x"]), vec![vec![Some(f64::NAN)]]),
            Err(LayoutError::NonFinite { field: "values" })
        );
        assert!(matches!(
            HeatGrid::new(labels(&["a"]), labels(&["x", "y"]), vec![vec![Some(1.0)]]),
            Err(LayoutError::InvalidValue {
                field: "values",
                ..
            })
        ));
    }

    #[test]
    fn correlation_grid_labels_both_axes_and_keeps_two_decimals() {
        let dates = (1..=4)
            .map(|d| Date::new(2026, 1, d).unwrap())
            .collect::<Vec<_>>();
        let a = ReturnSeries::new(dates.clone(), vec![0.01, -0.02, 0.03, 0.005]).unwrap();
        let b = ReturnSeries::new(dates.clone(), vec![0.02, -0.01, 0.025, -0.004]).unwrap();
        let c = ReturnSeries::new(dates, vec![-0.01, 0.02, -0.03, 0.001]).unwrap();
        let m = correlation_matrix(&[&a, &b, &c]).unwrap();
        let g = correlation_grid(&m, &labels(&["BTC", "ETH", "SOL"])).unwrap();
        assert_eq!(g.rows(), labels(&["BTC", "ETH", "SOL"]).as_slice());
        assert_eq!(g.columns(), g.rows());
        let r = m.get(0, 1).unwrap();
        assert_eq!(g.values()[0][1], Some((r * 100.0).round() / 100.0));
        assert_eq!(g.values()[1][0], g.values()[0][1]);
        assert_eq!(g.values()[2][2], Some(1.0));
        assert!(matches!(
            correlation_grid(&m, &labels(&["BTC", "ETH"])),
            Err(LayoutError::InvalidValue {
                field: "labels",
                ..
            })
        ));
    }

    #[test]
    fn cell_ink_is_whichever_of_black_and_white_reads_better() {
        assert_eq!(ink_on([1.0, 1.0, 1.0]), HeatInk::Dark);
        assert_eq!(ink_on([0.1, 0.1, 0.12]), HeatInk::Light);
        // Every fill a token can blend to over any surface keeps its ink at WCAG AA (4.5:1) for small text.
        let tokens = [
            [0.243, 0.388, 0.867],
            [0.671, 0.392, 0.0],
            [1.0, 0.792, 0.086],
        ];
        let surfaces = [[1.0, 1.0, 1.0], [0.133, 0.133, 0.129]];
        for hue in tokens {
            for surface in surfaces {
                for step in 0..=20 {
                    let fill = blend(hue, surface, f64::from(step) / 20.0);
                    let on = match ink_on(fill) {
                        HeatInk::Dark => [0.0; 3],
                        HeatInk::Light => [1.0; 3],
                    };
                    assert!(contrast_ratio(fill, on) >= 4.5, "{fill:?}");
                }
            }
        }
    }
}

mod signals_tests {
    use fin_ui::core::layout::{Point, Rect};
    use fin_ui::core::signals::{
        Age, DeadZone, QuadrantConfig, QuadrantInput, Regime, Signal, SignalDirection, bias_score,
        quadrant_layout, regime, signal_age,
    };

    use SignalDirection::{Long, Short};

    fn signal(direction: SignalDirection, weight: f64, strength: u32) -> Signal {
        Signal::new(direction, weight, strength).unwrap()
    }

    #[test]
    fn bias_is_the_weighted_net_strength_over_the_total_weight() {
        // 100 × (3 × 5/5 − 1 × 2/5) / (3 + 1) = 65; scaling every weight keeps it.
        let score = bias_score(&[signal(Long, 3.0, 5), signal(Short, 1.0, 2)]).unwrap();
        assert!((score - 65.0).abs() < 1e-9, "{score}");
        let scaled = bias_score(&[signal(Long, 30.0, 5), signal(Short, 10.0, 2)]).unwrap();
        assert!((scaled - score).abs() < 1e-9, "{scaled}");
        // A zero-weight signal counts for nothing.
        let ignored = bias_score(&[signal(Long, 1.0, 5), signal(Short, 0.0, 5)]).unwrap();
        assert!((ignored - 100.0).abs() < 1e-9, "{ignored}");
    }

    #[test]
    fn bias_reaches_its_bounds_only_at_full_strength_on_one_side() {
        let long = [
            signal(Long, 0.7, 5),
            signal(Long, 0.1, 5),
            signal(Long, 0.2, 5),
        ];
        assert_eq!(bias_score(&long), Some(100.0));
        let short = [signal(Short, 2.0, 5), signal(Short, 1.0, 5)];
        assert_eq!(bias_score(&short), Some(-100.0));
        assert_eq!(bias_score(&[signal(Long, 1.0, 1)]), Some(20.0));
    }

    #[test]
    fn bias_without_weighted_signals_is_none_not_zero() {
        assert_eq!(bias_score(&[]), None);
        assert_eq!(
            bias_score(&[signal(Long, 0.0, 5), signal(Short, 0.0, 3)]),
            None
        );
        // Balanced evidence is a real 0.
        assert_eq!(
            bias_score(&[signal(Long, 1.0, 4), signal(Short, 1.0, 4)]),
            Some(0.0)
        );
    }

    #[test]
    fn regimes_follow_the_signs_of_price_and_open_interest_changes() {
        let zero = DeadZone::default();
        assert_eq!(regime(1.0, 2.0, zero), Some(Regime::LongBuildUp));
        assert_eq!(regime(1.0, -2.0, zero), Some(Regime::ShortCovering));
        assert_eq!(regime(-1.0, 2.0, zero), Some(Regime::ShortBuildUp));
        assert_eq!(regime(-1.0, -2.0, zero), Some(Regime::LongLiquidation));
        // With no dead zone only an unchanged side is neutral.
        assert_eq!(regime(0.0, 2.0, zero), None);
        assert_eq!(regime(1e-9, -1e-9, zero), Some(Regime::ShortCovering));
    }

    #[test]
    fn moves_within_the_dead_zone_are_neutral() {
        let zone = DeadZone::new(0.5, 1.0).unwrap();
        assert_eq!(regime(0.5, 3.0, zone), None);
        assert_eq!(regime(-2.0, -1.0, zone), None);
        assert_eq!(regime(0.51, -1.01, zone), Some(Regime::ShortCovering));
        assert!(DeadZone::new(-0.1, 0.0).is_err());
    }

    fn config() -> QuadrantConfig {
        QuadrantConfig {
            rect: Rect::new(0.0, 0.0, 200.0, 100.0),
            max_radius: 20.0,
            min_radius: 2.0,
            target_ticks: 5,
            dead_zone: DeadZone::default(),
        }
    }

    fn asset(open_interest_change: f64, price_change: f64, open_interest: f64) -> QuadrantInput {
        QuadrantInput {
            open_interest_change,
            price_change,
            open_interest,
        }
    }

    #[test]
    fn quadrant_axes_are_symmetric_nice_extents_with_regimes_in_their_corners() {
        let assets = [
            asset(7.3, 2.1, 100.0),   // long build-up
            asset(-3.0, 1.0, 100.0),  // short covering
            asset(4.0, -0.4, 100.0),  // short build-up
            asset(-1.0, -0.8, 100.0), // long liquidation
        ];
        let l = quadrant_layout(&assets, &config()).unwrap();
        assert_eq!((l.x_extent, l.y_extent), (10.0, 3.0));
        assert_eq!(l.x_ticks.first().copied(), Some(-10.0));
        assert_eq!(l.x_ticks.last().copied(), Some(10.0));
        let origin = l.origin();
        assert_eq!((origin.x, origin.y), (100.0, 50.0));
        let corners: Vec<_> = l
            .points
            .iter()
            .map(|p| (p.center.x > origin.x, p.center.y < origin.y, p.regime))
            .collect();
        assert_eq!(
            corners,
            [
                (true, true, Some(Regime::LongBuildUp)),
                (false, true, Some(Regime::ShortCovering)),
                (true, false, Some(Regime::ShortBuildUp)),
                (false, false, Some(Regime::LongLiquidation)),
            ]
        );
        // Changes near ±f64::MAX: the extents pass f64::MAX / 2, the axes still span the rect.
        let wide = quadrant_layout(&[asset(-1.7e308, 1.7e308, 1.0)], &config()).unwrap();
        assert_eq!(
            (wide.x_at(-wide.x_extent), wide.x_at(wide.x_extent)),
            (0.0, 200.0)
        );
        assert_eq!(
            (wide.y_at(wide.y_extent), wide.y_at(-wide.y_extent)),
            (0.0, 100.0)
        );
        assert_eq!(wide.points[0].center, Point::new(0.0, 0.0));
        // Every change zero: one unit each way, the point at the center.
        let flat = quadrant_layout(&[asset(0.0, 0.0, 1.0)], &config()).unwrap();
        assert_eq!((flat.x_extent, flat.y_extent), (1.0, 1.0));
        assert_eq!(flat.points[0].center, flat.origin());
    }

    #[test]
    fn point_area_is_proportional_to_open_interest_above_the_least_radius() {
        let l = quadrant_layout(
            &[
                asset(1.0, 1.0, 400.0),
                asset(1.0, 1.0, 100.0),
                asset(1.0, 1.0, 0.1),
            ],
            &config(),
        )
        .unwrap();
        let radii: Vec<_> = l.points.iter().map(|p| p.radius).collect();
        assert_eq!(radii[0], 20.0);
        assert!((radii[1] - 10.0).abs() < 1e-9, "{radii:?}");
        assert_eq!(radii[2], 2.0);
        let none = quadrant_layout(&[asset(1.0, 1.0, 0.0)], &config()).unwrap();
        assert_eq!(none.points[0].radius, 2.0);
    }

    #[test]
    fn signal_age_takes_its_largest_whole_unit() {
        let as_of = "2026-12-09T12:00:00Z";
        let age = |at: &str| signal_age(at, as_of);
        assert_eq!(age("2026-12-09T11:59:01Z"), Some(Age::JustNow));
        assert_eq!(age("2026-12-09T11:59:00.000Z"), Some(Age::Minutes(1)));
        assert_eq!(age("2026-12-09T11:00:01Z"), Some(Age::Minutes(59)));
        assert_eq!(age("2026-12-09T09:30:00Z"), Some(Age::Hours(2)));
        assert_eq!(age("2026-12-06T12:00:00Z"), Some(Age::Days(3)));
        // Fired after the snapshot, or not a UTC timestamp: no age.
        assert_eq!(age("2026-12-09T12:00:01Z"), None);
        assert_eq!(age("2026-12-09"), None);
        assert_eq!(signal_age("2026-12-09T11:00:00Z", "2026-12-09"), None);
    }
}

mod derivatives_tests {
    use fin_ui::core::layout::{
        MarginLevel, MarginThresholds, drawdown_interval, margin_level, period_start,
    };
    use fin_ui::core::stats::{Date, ReturnSeries, StatsError, max_drawdown};

    fn dates(isos: &[&str]) -> Vec<Date> {
        isos.iter().map(|d| Date::from_iso(d).unwrap()).collect()
    }

    #[test]
    fn margin_level_turns_at_each_threshold() {
        let t = MarginThresholds::default();
        assert_eq!((t.warning, t.danger), (50.0, 80.0));
        assert_eq!(margin_level(49.99, t), MarginLevel::Normal);
        assert_eq!(margin_level(50.0, t), MarginLevel::Warning);
        assert_eq!(margin_level(80.0, t), MarginLevel::Danger);
    }

    #[test]
    fn period_start_keeps_the_trailing_days_through_the_last_date() {
        let d = dates(&["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-08"]);
        assert_eq!(period_start(&d, Some(7)), 2);
        assert_eq!(period_start(&d, Some(1)), 3);
        assert_eq!(period_start(&d, None), 0);
    }

    #[test]
    fn drawdown_interval_is_max_drawdown_peak_to_trough_on_the_values() {
        let d = dates(&[
            "2026-12-01",
            "2026-12-02",
            "2026-12-03",
            "2026-12-04",
            "2026-12-05",
        ]);
        let values = [100.0, 120.0, 90.0, 110.0, 96.0];
        let interval = drawdown_interval(&d, &values).unwrap().unwrap();
        assert_eq!((interval.peak, interval.trough), (1, 2));
        // The same depth core::stats reports for the value-to-value returns.
        let returns = vec![0.0, 0.2, -0.25, 110.0 / 90.0 - 1.0, 96.0 / 110.0 - 1.0];
        let stats = max_drawdown(&ReturnSeries::new(d.clone(), returns).unwrap()).unwrap();
        assert_eq!(interval.value, stats.value);

        assert_eq!(drawdown_interval(&d, &[1.0, 2.0, 3.0, 3.0, 4.0]), Ok(None));
        assert_eq!(
            drawdown_interval(&d, &[1.0, -2.0, -3.0, 3.0, 4.0]),
            Err(StatsError::NonPositiveWealth { index: 1 })
        );
    }
}

mod supply_tests {
    use fin_ui::core::layout::{
        LayoutError, SupplyInput, SupplyTier, supply_layout, unlock_shares, unlocking_within,
    };
    use fin_ui::core::stats::Date;

    fn date(iso: &str) -> Date {
        Date::from_iso(iso).unwrap()
    }

    fn input() -> SupplyInput {
        SupplyInput {
            price: Some(0.5),
            circulating: Some(4_000.0),
            total: Some(8_000.0),
            max: Some(10_000.0),
            unlocking: Some(500.0),
        }
    }

    #[test]
    fn tiers_split_the_max_supply_and_value_the_token() {
        let layout = supply_layout(input()).unwrap();
        let tier = |amount, percent| {
            Some(SupplyTier {
                amount,
                percent: Some(percent),
            })
        };
        assert_eq!(layout.circulating, tier(4_000.0, 40.0));
        assert_eq!(layout.unlocking, tier(500.0, 5.0));
        // Issued but neither circulating nor unlocking; the 2,000 not yet issued stay off the bar.
        assert_eq!(layout.locked, tier(3_500.0, 35.0));
        assert_eq!(layout.market_cap, Some(2_000.0));
        assert_eq!(layout.fully_diluted_value, Some(5_000.0));

        // Uncapped: the total is the diluted supply.
        let uncapped = supply_layout(SupplyInput {
            max: None,
            ..input()
        })
        .unwrap();
        assert_eq!(uncapped.circulating, tier(4_000.0, 50.0));
        assert_eq!(uncapped.fully_diluted_value, Some(4_000.0));
    }

    #[test]
    fn a_missing_figure_leaves_out_what_needs_it() {
        let layout = supply_layout(SupplyInput {
            price: None,
            total: None,
            unlocking: None,
            ..input()
        })
        .unwrap();
        assert_eq!(
            layout.circulating,
            Some(SupplyTier {
                amount: 4_000.0,
                percent: Some(40.0)
            })
        );
        assert_eq!((layout.unlocking, layout.locked), (None, None));
        assert_eq!(
            (layout.market_cap, layout.fully_diluted_value),
            (None, None)
        );

        let bare = supply_layout(SupplyInput {
            circulating: Some(10.0),
            ..SupplyInput::default()
        })
        .unwrap();
        assert_eq!(
            bare.circulating,
            Some(SupplyTier {
                amount: 10.0,
                percent: None
            })
        );
    }

    #[test]
    fn inconsistent_tiers_are_rejected() {
        let rejected = |field, reason| Err(LayoutError::InvalidValue { field, reason });
        assert_eq!(
            supply_layout(SupplyInput {
                circulating: Some(9_000.0),
                ..input()
            }),
            rejected("circulating", "exceeds total or max supply")
        );
        assert_eq!(
            supply_layout(SupplyInput {
                total: Some(12_000.0),
                ..input()
            }),
            rejected("total", "exceeds max supply")
        );
        assert_eq!(
            supply_layout(SupplyInput {
                unlocking: Some(4_001.0),
                ..input()
            }),
            rejected("unlocking", "exceeds locked supply")
        );
        assert_eq!(
            supply_layout(SupplyInput {
                price: Some(-1.0),
                ..input()
            }),
            rejected("price", "must not be negative")
        );
    }

    #[test]
    fn the_window_counts_unlocks_after_the_date_through_its_last_day() {
        let unlocks = [
            (date("2026-12-08"), 1.0),
            (date("2026-12-09"), 2.0),
            (date("2027-01-07"), 4.0),
            (date("2027-01-08"), 8.0),
        ];
        assert_eq!(unlocking_within(date("2026-12-08"), 30, &unlocks), Ok(6.0));
        assert_eq!(
            unlocking_within(date("2026-12-08"), 30, &[(date("2027-06-01"), -1.0)]),
            Err(LayoutError::InvalidValue {
                field: "unlocks.amount",
                reason: "must not be negative"
            })
        );
    }

    #[test]
    fn unlock_shares_are_of_circulating_supply_when_known() {
        assert_eq!(
            unlock_shares(Some(400.0), &[100.0, 4.0]),
            Ok(vec![Some(25.0), Some(1.0)])
        );
        assert_eq!(unlock_shares(None, &[100.0]), Ok(vec![None]));
        assert_eq!(unlock_shares(Some(0.0), &[100.0]), Ok(vec![None]));
    }
}

mod funding_tests {
    use super::assert_approx;
    use fin_ui::core::funding::{
        Settlement, Side, annualized_rate, cumulative_funding, settlements_per_year,
    };
    use fin_ui::core::stats::{StatsError, histogram_of, percentile_rank, z_score};

    #[test]
    fn annualization_counts_every_day_of_the_year_per_interval() {
        assert_eq!(settlements_per_year(8), Ok(1095.0));
        assert_approx(annualized_rate(0.01, 8).unwrap(), 10.95, 1e-12);
        assert_approx(annualized_rate(0.01, 4).unwrap(), 21.9, 1e-12);
        assert_approx(annualized_rate(-0.005, 1).unwrap(), -43.8, 1e-12);
        assert!(matches!(
            annualized_rate(0.01, 0),
            Err(StatsError::InvalidParameter {
                name: "interval_hours",
                ..
            })
        ));
        assert!(matches!(
            annualized_rate(f64::NAN, 8),
            Err(StatsError::InvalidParameter {
                name: "rate_percent",
                ..
            })
        ));
    }

    #[test]
    fn percentile_and_z_score_place_a_rate_in_its_window() {
        let window = [0.01, 0.02, 0.03, 0.04, 0.05];
        // Three below and one equal: (3 + 0.5) / 5.
        assert_approx(percentile_rank(&window, 0.04).unwrap(), 70.0, 1e-12);
        assert_eq!(percentile_rank(&window, 0.09), Ok(100.0));
        assert_eq!(percentile_rank(&window, -0.01), Ok(0.0));
        // Mean 0.03, sample standard deviation sqrt(0.00025).
        assert_approx(
            z_score(&window, 0.04).unwrap(),
            0.01 / 0.00025_f64.sqrt(),
            1e-9,
        );
        assert_eq!(percentile_rank(&[], 0.01), Err(StatsError::EmptySeries));
        assert_eq!(
            percentile_rank(&[0.01, f64::NAN], 0.01),
            Err(StatsError::NonFiniteValue { index: 1 })
        );
    }

    #[test]
    fn a_degenerate_window_ranks_but_has_no_z_score_or_histogram() {
        let flat = [0.01, 0.01, 0.01];
        assert_eq!(percentile_rank(&flat, 0.01), Ok(50.0));
        // Ninety equal rates, whose mean is not exactly 0.01 in f64, have no spread either.
        for window in [&flat[..], &[0.01; 90]] {
            assert_eq!(
                z_score(window, 0.02),
                Err(StatsError::ZeroVariance { context: "z_score" })
            );
        }
        assert_eq!(
            z_score(&[0.01], 0.02),
            Err(StatsError::InsufficientData {
                required: 2,
                actual: 1
            })
        );
        assert_eq!(
            histogram_of(&flat, 4),
            Err(StatsError::ZeroVariance {
                context: "histogram"
            })
        );
        assert_eq!(
            histogram_of(&[0.01, f64::INFINITY], 4),
            Err(StatsError::NonFiniteValue { index: 1 })
        );
        assert_eq!(histogram_of(&[], 4), Err(StatsError::EmptySeries));
    }

    #[test]
    fn histogram_of_counts_values_with_no_dates() {
        // Three settlements a day would break a dated series' strictly ascending days.
        let h = histogram_of(&[-0.01, 0.0, 0.01, 0.01, 0.03], 2).unwrap();
        let counts: Vec<_> = h.bins().iter().map(|b| b.count).collect();
        assert_eq!(counts, [2, 3]);
        assert_eq!((h.min(), h.max(), h.total_count()), (-0.01, 0.03, 5));
    }

    #[test]
    fn cumulative_funding_sums_the_settlements_inside_the_window() {
        const H: i64 = 3600;
        let settlements = [
            Settlement {
                time: 0,
                rate_percent: 0.01,
            },
            Settlement {
                time: 8 * H,
                rate_percent: -0.02,
            },
            Settlement {
                time: 16 * H,
                rate_percent: 0.03,
            },
        ];
        // (0, 16h]: the settlements at 8h and 16h, net +0.01% of 10,000; a long pays it.
        let long = cumulative_funding(&settlements, Side::Long, 10_000.0, 0, 16 * H).unwrap();
        assert_approx(long, -1.0, 1e-9);
        let short = cumulative_funding(&settlements, Side::Short, 10_000.0, 0, 16 * H).unwrap();
        assert_approx(short, 1.0, 1e-9);
        assert_eq!(
            cumulative_funding(&settlements, Side::Long, 10_000.0, 16 * H, 24 * H),
            Ok(0.0)
        );

        let invalid = |result: Result<f64, StatsError>, field: &str| {
            assert!(
                matches!(result, Err(StatsError::InvalidParameter { name, .. }) if name == field),
                "{result:?}"
            );
        };
        invalid(
            cumulative_funding(&settlements, Side::Long, -1.0, 0, H),
            "notional",
        );
        invalid(
            cumulative_funding(&settlements, Side::Long, 1.0, H, 0),
            "from",
        );
        let unsorted = [settlements[1], settlements[0]];
        invalid(
            cumulative_funding(&unsorted, Side::Long, 1.0, 0, H),
            "settlements",
        );
        let broken = [Settlement {
            time: 0,
            rate_percent: f64::NAN,
        }];
        assert_eq!(
            cumulative_funding(&broken, Side::Long, 1.0, -H, H),
            Err(StatsError::NonFiniteValue { index: 0 })
        );
    }
}

mod book_tests {
    use fin_ui::core::book::{BookError, Depth, Level, PriceBand, Side, visible_bands};

    use super::assert_approx;

    fn levels(pairs: &[(f64, f64)]) -> Vec<Level> {
        pairs
            .iter()
            .map(|&(price, quantity)| Level { price, quantity })
            .collect()
    }

    fn book() -> Depth {
        Depth::new(
            &levels(&[(100.0, 1.0), (99.0, 2.0), (98.0, 3.0)]),
            &levels(&[(101.0, 1.5), (102.0, 0.5)]),
        )
        .unwrap()
    }

    #[test]
    fn depth_sums_each_side_from_its_best_level_and_steps_its_outline() {
        let book = book();
        let cum = |side| -> Vec<(f64, f64)> {
            book.side(side)
                .iter()
                .map(|l| (l.cum_base, l.cum_quote))
                .collect()
        };
        assert_eq!(cum(Side::Bid), [(1.0, 100.0), (3.0, 298.0), (6.0, 592.0)]);
        assert_eq!(cum(Side::Ask), [(1.5, 151.5), (2.0, 202.5)]);
        assert_eq!(book.max_cum_base(), 6.0);
        // Selling down to a price fills every bid at or above it: between 98 and 99 that is the 100 and 99 bids.
        assert_eq!(
            book.outline(Side::Bid),
            [
                (98.0, 6.0),
                (98.0, 3.0),
                (99.0, 3.0),
                (99.0, 1.0),
                (100.0, 1.0)
            ]
        );
        assert_eq!(
            book.outline(Side::Ask),
            [(101.0, 1.5), (102.0, 1.5), (102.0, 2.0)]
        );
        let ascending: Vec<_> = book.ascending().iter().map(|l| (l.0, l.1)).collect();
        assert_eq!(
            ascending,
            [
                (Side::Bid, 2),
                (Side::Bid, 1),
                (Side::Bid, 0),
                (Side::Ask, 0),
                (Side::Ask, 1)
            ]
        );
    }

    #[test]
    fn mid_and_spread_need_both_sides() {
        let book = book();
        assert_eq!((book.mid(), book.spread()), (Some(100.5), Some(1.0)));
        let one_sided = Depth::new(&levels(&[(100.0, 1.0)]), &[]).unwrap();
        assert_eq!((one_sided.mid(), one_sided.spread()), (None, None));
        assert_eq!(one_sided.summary(Side::Bid, 0).unwrap().distance, None);
    }

    #[test]
    fn a_row_summary_fills_the_side_through_that_level() {
        let book = book();
        let row = book.summary(Side::Bid, 1).unwrap();
        assert_eq!(
            (row.side, row.price, row.cum_base, row.cum_quote),
            (Side::Bid, 99.0, 3.0, 298.0)
        );
        assert_approx(row.average_price, 298.0 / 3.0, 1e-12);
        assert_approx(row.distance.unwrap(), (99.0 - 100.5) / 100.5, 1e-15);
        let ask = book.summary(Side::Ask, 1).unwrap();
        assert_eq!(ask.average_price, 101.25);
        assert!(ask.distance.unwrap() > 0.0);
        assert_eq!(book.summary(Side::Ask, 2), None);
    }

    #[test]
    fn books_that_cannot_be_read_are_rejected() {
        let bids = levels(&[(100.0, 1.0)]);
        let asks = levels(&[(101.0, 1.0)]);
        assert_eq!(Depth::new(&[], &[]), Err(BookError::Empty));
        assert_eq!(
            Depth::new(&levels(&[(100.0, 1.0), (f64::NAN, 1.0)]), &asks),
            Err(BookError::NonFinite {
                side: Side::Bid,
                index: 1
            })
        );
        assert_eq!(
            Depth::new(&bids, &levels(&[(101.0, 0.0)])),
            Err(BookError::NonPositive {
                side: Side::Ask,
                index: 0
            })
        );
        // A repeated price is out of order too.
        assert_eq!(
            Depth::new(&levels(&[(100.0, 1.0), (100.0, 2.0)]), &asks),
            Err(BookError::Unsorted {
                side: Side::Bid,
                index: 1
            })
        );
        assert_eq!(
            Depth::new(&bids, &levels(&[(102.0, 1.0), (101.5, 1.0)])),
            Err(BookError::Unsorted {
                side: Side::Ask,
                index: 1
            })
        );
        // A locked book (bid equal to ask) is crossed.
        assert_eq!(
            Depth::new(&bids, &levels(&[(100.0, 1.0)])),
            Err(BookError::Crossed)
        );
    }

    #[test]
    fn visible_bands_clip_to_the_range_and_weigh_against_the_largest() {
        let bands = [
            PriceBand {
                low: 90.0,
                high: 95.0,
                size: 50.0,
            },
            PriceBand {
                low: 104.0,
                high: 110.0,
                size: 200.0,
            },
            PriceBand {
                low: 120.0,
                high: 125.0,
                size: 400.0,
            },
        ];
        let shown = visible_bands(&bands, 92.0, 106.0).unwrap();
        let got: Vec<_> = shown
            .iter()
            .map(|b| (b.index, b.low, b.high, b.weight))
            .collect();
        // The band outside the range draws nothing but still sets the scale of the weights.
        assert_eq!(got, [(0, 92.0, 95.0, 0.125), (1, 104.0, 106.0, 0.5)]);
        assert_eq!(visible_bands(&[], 92.0, 106.0), Ok(Vec::new()));
        let inverted = PriceBand {
            low: 95.0,
            high: 90.0,
            size: 1.0,
        };
        assert_eq!(
            visible_bands(&[bands[0], inverted], 0.0, 1.0),
            Err(BookError::InvalidBand { index: 1 })
        );
    }
}

mod ladder_tests {
    use fin_ui::core::book::{Depth, Level, Side};

    fn book() -> Depth {
        let levels = |pairs: &[(f64, f64)]| -> Vec<Level> {
            pairs
                .iter()
                .map(|&(price, quantity)| Level { price, quantity })
                .collect()
        };
        Depth::new(
            &levels(&[(100.0, 1.0), (99.0, 2.0), (98.0, 3.0)]),
            &levels(&[(101.0, 1.5), (102.0, 0.5)]),
        )
        .unwrap()
    }

    #[test]
    fn the_ladder_runs_asks_down_to_the_best_then_bids_out() {
        let book = book();
        assert_eq!(
            book.ladder(usize::MAX),
            [
                (Side::Ask, 1),
                (Side::Ask, 0),
                (Side::Bid, 0),
                (Side::Bid, 1),
                (Side::Bid, 2)
            ]
        );
        assert_eq!(book.max_cum_base_within(usize::MAX), 6.0);
    }

    #[test]
    fn a_capped_ladder_keeps_the_nearest_levels_and_scales_to_them() {
        let book = book();
        assert_eq!(
            book.ladder(1),
            [(Side::Ask, 0), (Side::Bid, 0)],
            "one level a side"
        );
        assert_eq!(book.cum_base_within(Side::Bid, 2), Some(3.0));
        assert_eq!(book.cum_base_within(Side::Ask, 2), Some(2.0));
        assert_eq!(book.max_cum_base_within(2), 3.0);
        assert_eq!(book.cum_base_within(Side::Bid, 0), None);
        assert_eq!(book.max_cum_base_within(0), 0.0);
    }
}

mod chips_tests {
    use fin_ui::core::chips::{ChipError, Chips, CostLevel};

    use super::assert_approx;

    fn levels(pairs: &[(f64, f64)]) -> Vec<CostLevel> {
        pairs
            .iter()
            .map(|&(price, share)| CostLevel { price, share })
            .collect()
    }

    #[test]
    fn shares_weigh_against_their_total_and_profit_is_below_the_price() {
        // Percents summing to 50, not 100: each counts against the total.
        let chips = Chips::new(&levels(&[(9.0, 10.0), (10.0, 15.0), (11.0, 25.0)]), 10.0).unwrap();
        let shares: Vec<f64> = chips.levels.iter().map(|l| l.share).collect();
        assert_eq!(shares, [0.2, 0.3, 0.5]);
        // The level at the current price breaks even: only the 9.0 level is in profit.
        assert_approx(chips.profitable, 0.2, 1e-12);
        assert_approx(
            chips.average_cost,
            9.0 * 0.2 + 10.0 * 0.3 + 11.0 * 0.5,
            1e-12,
        );
        assert_eq!(chips.max_share, 0.5);
    }

    #[test]
    fn a_price_beyond_the_levels_puts_every_holding_in_profit_or_none() {
        let pairs = [(9.0, 1.0), (10.0, 0.0), (11.0, 3.0)];
        assert_eq!(Chips::new(&levels(&pairs), 12.0).unwrap().profitable, 1.0);
        assert_eq!(Chips::new(&levels(&pairs), 8.0).unwrap().profitable, 0.0);
    }

    /// Asserts each level's band, centered on its price, is positive, inside the domain and clear of its neighbor.
    fn assert_bands_fit(chips: &Chips) {
        let (low, high) = chips.domain();
        let spans: Vec<(f64, f64)> = chips
            .levels
            .iter()
            .zip(chips.bands())
            .map(|(l, band)| {
                assert!(band > 0.0);
                (l.price - band / 2.0, l.price + band / 2.0)
            })
            .collect();
        assert!(spans[0].0 >= low - 1e-12 && spans[spans.len() - 1].1 <= high + 1e-12);
        assert!(spans.windows(2).all(|w| w[0].1 <= w[1].0 + 1e-12));
    }

    #[test]
    fn uneven_levels_get_their_own_bands_clear_of_each_other_and_inside_the_plot() {
        let chips = Chips::new(&levels(&[(9.0, 1.0), (9.01, 1.0), (12.0, 1.0)]), 10.0).unwrap();
        assert_bands_fit(&chips);
        // The 12.0 level is not squeezed to the 0.01 gap between the other two.
        let bands = chips.bands();
        assert!(bands[2] > 100.0 * bands[1]);
    }

    #[test]
    fn a_current_price_far_from_the_levels_keeps_their_bands_inside_the_plot() {
        let chips = Chips::new(&levels(&[(9.0, 1.0), (10.0, 1.0)]), 100.0).unwrap();
        assert_bands_fit(&chips);
        assert_eq!(chips.domain(), (8.5, 100.5));
    }

    #[test]
    fn a_distribution_it_cannot_read_is_rejected() {
        let ok = levels(&[(9.0, 1.0), (10.0, 2.0)]);
        assert_eq!(Chips::new(&[], 10.0), Err(ChipError::Empty));
        assert_eq!(Chips::new(&ok, 0.0), Err(ChipError::InvalidPrice));
        assert_eq!(Chips::new(&ok, f64::NAN), Err(ChipError::InvalidPrice));
        assert_eq!(
            Chips::new(&levels(&[(9.0, 1.0), (10.0, f64::INFINITY)]), 10.0),
            Err(ChipError::NonFinite { index: 1 })
        );
        assert_eq!(
            Chips::new(&levels(&[(9.0, -1.0)]), 10.0),
            Err(ChipError::OutOfRange { index: 0 })
        );
        assert_eq!(
            Chips::new(&levels(&[(0.0, 1.0)]), 10.0),
            Err(ChipError::OutOfRange { index: 0 })
        );
        // A repeated price is out of order too.
        assert_eq!(
            Chips::new(&levels(&[(9.0, 1.0), (9.0, 1.0)]), 10.0),
            Err(ChipError::Unsorted { index: 1 })
        );
        assert_eq!(
            Chips::new(&levels(&[(9.0, 0.0), (10.0, 0.0)]), 10.0),
            Err(ChipError::NoHoldings)
        );
    }
}

mod marker_tests {
    use fin_ui::core::kline::{Session, marker_bar};

    #[test]
    fn a_trading_marker_sits_on_its_session_and_a_closed_day_has_none() {
        let dates = ["2026-12-23", "2026-12-24", "2026-12-28"];
        assert_eq!(
            marker_bar(&dates, "2026-12-24", Session::TradingDay),
            Some(1)
        );
        assert_eq!(marker_bar(&dates, "2026-12-25", Session::TradingDay), None);
        assert_eq!(marker_bar(&dates, "2026-12-22", Session::TradingDay), None);
    }

    #[test]
    fn a_continuous_date_is_the_first_bar_of_its_utc_day() {
        let hours = [
            "2026-12-15T22:00:00Z",
            "2026-12-16T02:00:00Z",
            "2026-12-16T06:00:00Z",
        ];
        assert_eq!(
            marker_bar(&hours, "2026-12-16", Session::Continuous),
            Some(1)
        );
        assert_eq!(marker_bar(&hours, "2026-12-17", Session::Continuous), None);
        assert_eq!(marker_bar(&hours, "2026-02-30", Session::Continuous), None);
    }

    #[test]
    fn a_continuous_timestamp_sits_on_the_bar_whose_interval_holds_it() {
        // Four-hour bars with the 08:00 bar missing.
        let bars = [
            "2026-12-04T00:00:00Z",
            "2026-12-04T04:00:00Z",
            "2026-12-04T12:00:00Z",
        ];
        let at = |time| marker_bar(&bars, time, Session::Continuous);
        assert_eq!(at("2026-12-04T05:30:00Z"), Some(1));
        assert_eq!(
            at("2026-12-04T15:59:59Z"),
            Some(2),
            "the last bar keeps one interval"
        );
        assert_eq!(at("2026-12-04T09:00:00Z"), None, "in the gap");
        assert_eq!(at("2026-12-04T16:00:00Z"), None, "after the last bar");
        assert_eq!(at("2026-12-03T23:00:00Z"), None, "before the first bar");
        // A lone bar holds its own time only.
        let lone = ["2026-12-04T00:00:00Z"];
        assert_eq!(
            marker_bar(&lone, "2026-12-04T00:00:00Z", Session::Continuous),
            Some(0)
        );
        assert_eq!(
            marker_bar(&lone, "2026-12-04T00:30:00Z", Session::Continuous),
            None
        );
    }
}

mod next_unlock_tests {
    use fin_ui::core::layout::next_unlock;
    use fin_ui::core::stats::Date;

    #[test]
    fn the_next_unlock_is_the_first_after_the_snapshot() {
        let date = |iso| Date::from_iso(iso).unwrap();
        let unlocks = [date("2026-11-16"), date("2026-12-08"), date("2026-12-16")];
        assert_eq!(next_unlock(date("2026-12-08"), &unlocks), Some(2));
        assert_eq!(next_unlock(date("2026-12-16"), &unlocks), None);
    }
}

mod radar {
    use std::f64::consts::FRAC_PI_2;

    use fin_ui::core::layout::{LayoutError, Point, RadarConfig, radar_axis_maxima, radar_layout};

    use super::assert_approx;

    fn config() -> RadarConfig {
        RadarConfig::new(Point::new(100.0, 100.0), 50.0, 4)
    }

    #[test]
    fn spokes_start_at_twelve_and_go_clockwise() {
        let l = radar_layout(&[1.0; 4], &[], &config()).unwrap();
        assert_eq!(l.spokes.len(), 4);
        assert_approx(l.spokes[0].angle, -FRAC_PI_2, 1e-12);
        // 12, 3, 6 and 9 o'clock in screen coordinates (y grows down).
        let ends = [(100.0, 50.0), (150.0, 100.0), (100.0, 150.0), (50.0, 100.0)];
        for (spoke, (x, y)) in l.spokes.iter().zip(ends) {
            assert_approx(spoke.end.x, x, 1e-9);
            assert_approx(spoke.end.y, y, 1e-9);
        }
        let label = l.spokes[1].label_anchor(6.0);
        assert_approx(label.x, 156.0, 1e-9);
        assert_approx(label.y, 100.0, 1e-9);
    }

    #[test]
    fn rings_are_evenly_spaced() {
        let l = radar_layout(&[1.0; 5], &[], &config()).unwrap();
        assert_eq!(l.rings.len(), 4);
        for (k, ring) in l.rings.iter().enumerate() {
            assert_eq!(ring.len(), 5);
            let r = 50.0 * (k + 1) as f64 / 4.0;
            for p in ring {
                assert_approx(
                    ((p.x - 100.0).powi(2) + (p.y - 100.0).powi(2)).sqrt(),
                    r,
                    1e-9,
                );
            }
        }
    }

    #[test]
    fn values_scale_by_their_axis_and_clamp() {
        let series = vec![vec![5.0, 50.0, -3.0, f64::NAN, 400.0]];
        let l = radar_layout(&[10.0, 100.0, 10.0, 10.0, 200.0], &series, &config()).unwrap();
        let distance = |p: &Point| ((p.x - 100.0).powi(2) + (p.y - 100.0).powi(2)).sqrt();
        let d: Vec<f64> = l.series[0].iter().map(distance).collect();
        assert_approx(d[0], 25.0, 1e-9);
        assert_approx(d[1], 25.0, 1e-9);
        assert_approx(d[2], 0.0, 1e-9);
        assert_approx(d[3], 0.0, 1e-9);
        assert_approx(d[4], 50.0, 1e-9);
    }

    #[test]
    fn maxima_default_to_the_largest_value() {
        let series = vec![vec![1.0, 4.0, f64::NAN], vec![3.0, 2.0, -1.0]];
        assert_eq!(
            radar_axis_maxima(&[None, Some(10.0), Some(0.0)], &series),
            vec![3.0, 10.0, 1.0]
        );
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(
            radar_layout(&[], &[], &config()),
            Err(LayoutError::EmptyInput { field: "maxima" })
        );
        assert!(matches!(
            radar_layout(&[1.0, 1.0], &[], &config()),
            Err(LayoutError::InvalidValue {
                field: "maxima",
                ..
            })
        ));
        assert!(matches!(
            radar_layout(&[1.0, 0.0, 1.0], &[], &config()),
            Err(LayoutError::InvalidValue {
                field: "maxima",
                ..
            })
        ));
        assert!(matches!(
            radar_layout(&[1.0; 3], &[vec![1.0, 2.0]], &config()),
            Err(LayoutError::InvalidValue {
                field: "series",
                ..
            })
        ));
        assert_eq!(
            radar_layout(&[1.0; 3], &[vec![1.0, f64::INFINITY, 0.0]], &config()),
            Err(LayoutError::NonFinite { field: "series" })
        );
        let mut c = config();
        c.rings = 0;
        assert!(matches!(
            radar_layout(&[1.0; 3], &[], &c),
            Err(LayoutError::InvalidValue {
                field: "config.rings",
                ..
            })
        ));
        c = config();
        c.radius = -1.0;
        assert!(radar_layout(&[1.0; 3], &[], &c).is_err());
    }
}
