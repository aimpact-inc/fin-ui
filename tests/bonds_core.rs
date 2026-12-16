use std::error::Error;

use fin_ui::base::Locale as DisplayLocale;
use fin_ui::cards::spec::ChangeKind;
use fin_ui::core::bonds::{
    BondDate, BondError, BondTerms, Compounding, DayCount, accrued_interest, convexity,
    days_between, default_settlement_date, dv01, estimated_principal, g_spread_bps,
    macaulay_duration, modified_duration, price_from_yield, valuate_from_price, valuate_from_yield,
    year_fraction, yield_from_price,
};
use fin_ui::core::format::{
    ChangeUnit, Comparison, Delta, Direction, Figure, Locale, Measure, NO_VALUE, figure_value,
    format_change, format_difference, format_figure, format_signed_bps, labels,
};
use fin_ui::exports::{FigureValue, FinanceExports};
use nsh_core::element::from_json;
use serde_json::json;

fn assert_abs_close(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(actual.is_finite(), "{label}: non-finite actual {actual}");
    let diff = (actual - expected).abs();
    assert!(
        diff <= tol,
        "{label}: expected {expected:.12}, got {actual:.12} (diff {diff:.3e} > {tol:.1e})"
    );
}

fn assert_rel_close(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(actual.is_finite(), "{label}: non-finite actual {actual}");
    let scale = expected.abs().max(1e-12);
    let err = (actual - expected).abs() / scale;
    assert!(
        err <= tol,
        "{label}: expected {expected:.12}, got {actual:.12} (rel err {err:.3e} > {tol:.1e})"
    );
}

#[test]
fn measure_bps_formats_figures_deltas_and_exports_across_locales() {
    assert_eq!(Measure::Bps.difference(), Measure::Bps);

    for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant] {
        assert_eq!(labels(locale).bps, " bp");
        assert_eq!(
            format_figure(Figure::new(Measure::Bps, Some(25.0)), locale),
            "25 bp"
        );
        assert_eq!(
            format_figure(Figure::new(Measure::Bps, Some(-5.5)), locale),
            "−5.5 bp"
        );
        assert_eq!(
            format_figure(Figure::new(Measure::Bps, Some(0.0)), locale),
            "0 bp"
        );
        assert_eq!(
            format_figure(Figure::new(Measure::Bps, Some(-0.0)), locale),
            "0 bp"
        );
        assert_eq!(
            format_figure(Figure::new(Measure::Bps, Some(1250.25)), locale),
            "1,250.25 bp"
        );
        assert_eq!(
            format_figure(Figure::new(Measure::Bps, None), locale),
            NO_VALUE
        );

        let diff_up = format_difference(
            Comparison::new(Measure::Bps, Some(150.0), Some(137.5)),
            locale,
        );
        assert_eq!(
            diff_up,
            Delta {
                direction: Some(Direction::Up),
                text: "▲ +12.5 bp".to_owned(),
            }
        );

        let diff_down = format_difference(
            Comparison::new(Measure::Bps, Some(130.0), Some(135.5)),
            locale,
        );
        assert_eq!(
            diff_down,
            Delta {
                direction: Some(Direction::Down),
                text: "▼ −5.5 bp".to_owned(),
            }
        );

        let change = format_change(Measure::Bps, Some(-4.25), ChangeUnit::Abs, locale);
        assert_eq!(
            change,
            Delta {
                direction: Some(Direction::Down),
                text: "▼ −4.25 bp".to_owned(),
            }
        );
    }

    assert_eq!(
        figure_value(Figure::new(Measure::Bps, Some(-5.5))),
        Some(-5.5)
    );
    assert_eq!(figure_value(Figure::new(Measure::Bps, None)), None);

    // JS export layer accepts `{ kind: "bps" }` cleanly.
    assert_eq!(
        from_json::<Measure>(&json!({ "kind": "bps" })).unwrap(),
        Measure::Bps
    );
    let fig: Figure = from_json(&json!({ "kind": "bps", "value": -5.5 })).unwrap();
    assert_eq!(fig, Figure::new(Measure::Bps, Some(-5.5)));
    assert_eq!(
        FinanceExports::format_figure(fig, DisplayLocale::En),
        "−5.5 bp"
    );
    let cmp: Comparison =
        from_json(&json!({ "kind": "bps", "current": 140.0, "previous": 127.5 })).unwrap();
    assert_eq!(
        FinanceExports::format_difference(cmp, DisplayLocale::ZhHans),
        Delta {
            direction: Some(Direction::Up),
            text: "▲ +12.5 bp".to_owned(),
        }
    );
    assert_eq!(
        FinanceExports::format_change(
            Measure::Bps,
            FigureValue(Some(8.0)),
            ChangeKind::Abs,
            DisplayLocale::ZhHk,
        ),
        Delta {
            direction: Some(Direction::Up),
            text: "▲ +8 bp".to_owned(),
        }
    );
}

#[test]
fn format_signed_bps_uses_unicode_minus_fixed_places_and_direction() {
    for locale in [Locale::En, Locale::ZhHans, Locale::ZhHant] {
        assert_eq!(
            format_signed_bps(Some(12.5), 1, locale),
            Delta {
                direction: Some(Direction::Up),
                text: "+12.5 bp".to_owned(),
            }
        );
        assert_eq!(
            format_signed_bps(Some(-4.0), 1, locale),
            Delta {
                direction: Some(Direction::Down),
                text: "−4.0 bp".to_owned(),
            }
        );
        assert_eq!(
            format_signed_bps(Some(0.0), 1, locale),
            Delta {
                direction: Some(Direction::Flat),
                text: "0.0 bp".to_owned(),
            }
        );
        assert_eq!(
            format_signed_bps(Some(-0.0), 0, locale),
            Delta {
                direction: Some(Direction::Flat),
                text: "0 bp".to_owned(),
            }
        );
        // Tiny negative value that rounds to zero becomes flat with no minus sign.
        assert_eq!(
            format_signed_bps(Some(-0.04), 1, locale),
            Delta {
                direction: Some(Direction::Flat),
                text: "0.0 bp".to_owned(),
            }
        );
        assert_eq!(
            format_signed_bps(Some(1234.56), 1, locale),
            Delta {
                direction: Some(Direction::Up),
                text: "+1,234.6 bp".to_owned(),
            }
        );
        assert_eq!(
            format_signed_bps(None, 1, locale),
            Delta {
                direction: None,
                text: NO_VALUE.to_owned(),
            }
        );
        assert_eq!(
            format_signed_bps(Some(f64::NAN), 1, locale),
            Delta {
                direction: None,
                text: NO_VALUE.to_owned(),
            }
        );
        assert_eq!(
            format_signed_bps(Some(f64::INFINITY), 1, locale),
            Delta {
                direction: None,
                text: NO_VALUE.to_owned(),
            }
        );
    }
}

#[test]
fn bond_date_parse_format_leap_years_and_day_count_conventions() {
    // Valid and invalid parsing (including leap-year century rules).
    let leap = BondDate::parse("2024-02-29").unwrap();
    assert_eq!(
        leap,
        BondDate {
            year: 2024,
            month: 2,
            day: 29
        }
    );
    assert_eq!(leap.format(), "2024-02-29");
    assert_eq!(leap.to_string(), "2024-02-29");
    assert_eq!(
        BondDate::parse(" 2026-03-15 ").unwrap().format(),
        "2026-03-15"
    );
    assert!(BondDate::parse("2000-02-29").is_some());
    assert!(BondDate::parse("1900-02-29").is_none());
    assert!(BondDate::parse("2100-02-29").is_none());
    assert!(BondDate::parse("2025-02-29").is_none());
    assert!(BondDate::parse("2025-00-10").is_none());
    assert!(BondDate::parse("2025-13-10").is_none());
    assert!(BondDate::parse("2025-04-31").is_none());
    assert!(BondDate::parse("2025-04-00").is_none());
    assert!(BondDate::parse("2025-4-01").is_none());
    assert!(BondDate::parse("+025-01-01").is_none());

    // add_days & days_between across leap day and year boundaries.
    let feb28_leap = BondDate::parse("2024-02-28").unwrap();
    assert_eq!(
        feb28_leap.add_days(1),
        BondDate::parse("2024-02-29").unwrap()
    );
    assert_eq!(
        feb28_leap.add_days(2),
        BondDate::parse("2024-03-01").unwrap()
    );
    assert_eq!(
        BondDate::default_settlement_date(feb28_leap),
        BondDate::parse("2024-03-01").unwrap()
    );
    assert_eq!(
        default_settlement_date(BondDate::parse("2025-12-30").unwrap()),
        BondDate::parse("2026-01-01").unwrap()
    );

    let feb28_non_leap = BondDate::parse("2025-02-28").unwrap();
    assert_eq!(
        feb28_non_leap.add_days(1),
        BondDate::parse("2025-03-01").unwrap()
    );
    assert_eq!(
        BondDate::parse("2024-03-01").unwrap().add_days(-2),
        feb28_leap
    );
    assert_eq!(
        days_between(
            BondDate::parse("2024-01-01").unwrap(),
            BondDate::parse("2025-01-01").unwrap()
        ),
        366
    );
    assert_eq!(
        BondDate::days_between(
            BondDate::parse("2025-01-01").unwrap(),
            BondDate::parse("2026-01-01").unwrap()
        ),
        365
    );
    assert_eq!(
        days_between(
            BondDate::parse("2025-01-01").unwrap(),
            BondDate::parse("2024-01-01").unwrap()
        ),
        -366
    );

    // Day-count year fractions.
    let d_2024_start = BondDate::parse("2024-01-01").unwrap();
    let d_2024_mid = BondDate::parse("2024-07-01").unwrap();
    let d_2025_start = BondDate::parse("2025-01-01").unwrap();
    let d_2023_mid = BondDate::parse("2023-07-01").unwrap();

    assert_abs_close(
        year_fraction(d_2024_start, d_2025_start, DayCount::Act360),
        366.0 / 360.0,
        1e-12,
        "act360 leap year",
    );
    assert_abs_close(
        year_fraction(d_2024_start, d_2025_start, DayCount::Act365),
        366.0 / 365.0,
        1e-12,
        "act365 leap year",
    );
    assert_abs_close(
        year_fraction(d_2024_start, d_2025_start, DayCount::ActAct),
        1.0,
        1e-12,
        "actact full leap year",
    );
    assert_abs_close(
        year_fraction(d_2024_start, d_2024_mid, DayCount::ActAct),
        182.0 / 366.0,
        1e-12,
        "actact within leap year",
    );
    // Cross-year spanning non-leap 2023 and leap 2024.
    let cross_expected = 184.0 / 365.0 + 182.0 / 366.0;
    assert_abs_close(
        year_fraction(d_2023_mid, d_2024_mid, DayCount::ActAct),
        cross_expected,
        1e-12,
        "actact cross non-leap to leap",
    );
    // Act/Act additivity across an intermediate date.
    let d_2026_oct = BondDate::parse("2026-10-15").unwrap();
    assert_abs_close(
        year_fraction(d_2023_mid, d_2024_mid, DayCount::ActAct)
            + year_fraction(d_2024_mid, d_2026_oct, DayCount::ActAct),
        year_fraction(d_2023_mid, d_2026_oct, DayCount::ActAct),
        1e-12,
        "actact additivity",
    );

    // 30/360 Bond Basis rules (31st day clamping).
    assert_abs_close(
        year_fraction(
            BondDate::parse("2025-01-15").unwrap(),
            BondDate::parse("2025-07-15").unwrap(),
            DayCount::Thirty360,
        ),
        0.5,
        1e-12,
        "30/360 6 months",
    );
    assert_abs_close(
        year_fraction(
            BondDate::parse("2025-01-31").unwrap(),
            BondDate::parse("2025-07-31").unwrap(),
            DayCount::Thirty360,
        ),
        0.5,
        1e-12,
        "30/360 31st to 31st",
    );
    assert_abs_close(
        year_fraction(
            BondDate::parse("2025-01-30").unwrap(),
            BondDate::parse("2025-01-31").unwrap(),
            DayCount::Thirty360,
        ),
        0.0,
        1e-12,
        "30/360 30th to 31st",
    );
    assert_abs_close(
        year_fraction(
            BondDate::parse("2025-01-29").unwrap(),
            BondDate::parse("2025-01-31").unwrap(),
            DayCount::Thirty360,
        ),
        2.0 / 360.0,
        1e-12,
        "30/360 29th to 31st",
    );
    // Antisymmetry and equality.
    assert_eq!(year_fraction(d_2024_mid, d_2024_mid, DayCount::ActAct), 0.0);
    assert_abs_close(
        year_fraction(d_2024_mid, d_2023_mid, DayCount::ActAct),
        -cross_expected,
        1e-12,
        "actact reversed dates",
    );
}

#[test]
fn par_bond_identity_holds_across_all_compounding_modes() {
    assert_eq!(Compounding::Annual.periods_per_year(), 1.0);
    assert_eq!(Compounding::SemiAnnual.periods_per_year(), 2.0);
    assert_eq!(Compounding::Quarterly.periods_per_year(), 4.0);

    for compounding in [
        Compounding::Annual,
        Compounding::SemiAnnual,
        Compounding::Quarterly,
    ] {
        for &(coupon, years) in &[(3.5, 2.0), (5.0, 5.0), (6.25, 10.0), (4.0, 30.0)] {
            let terms =
                BondTerms::from_years(200_000.0, coupon, years, compounding, DayCount::Act365);
            let v = valuate_from_yield(&terms, coupon).unwrap();
            assert_abs_close(v.clean_price, 100.0, 1e-11, "par clean price");
            assert_abs_close(v.dirty_price, 100.0, 1e-11, "par dirty price");
            assert_abs_close(v.accrued_interest, 0.0, 1e-12, "par accrued");
            assert_abs_close(v.ytm_percent, coupon, 1e-12, "par ytm");
            assert_abs_close(
                v.current_yield_percent.unwrap(),
                coupon,
                1e-11,
                "par current yield",
            );
            assert_abs_close(v.estimated_principal, 200_000.0, 1e-8, "par principal");

            let solved_ytm = yield_from_price(&terms, 100.0).unwrap();
            assert_abs_close(solved_ytm, coupon, 1e-10, "par yield_from_price");
        }
    }
}

#[test]
fn price_and_yield_roundtrip_across_all_compounding_and_day_count_modes() {
    let settlement = BondDate::parse("2026-03-15").unwrap();
    let maturities = [
        BondDate::parse("2026-06-15").unwrap(),
        BondDate::parse("2027-09-20").unwrap(),
        BondDate::parse("2031-03-15").unwrap(),
        BondDate::parse("2056-05-01").unwrap(),
    ];

    for day_count in [
        DayCount::Act360,
        DayCount::Act365,
        DayCount::ActAct,
        DayCount::Thirty360,
    ] {
        for compounding in [
            Compounding::Annual,
            Compounding::SemiAnnual,
            Compounding::Quarterly,
        ] {
            for &maturity in &maturities {
                for &coupon in &[0.0, 2.5, 5.75, 9.0] {
                    let terms = BondTerms::from_dates(
                        100_000.0,
                        coupon,
                        settlement,
                        maturity,
                        compounding,
                        day_count,
                        false,
                    )
                    .unwrap();

                    for &ytm in &[-0.5, 0.0, 1.75, 5.25, 14.5] {
                        let clean = price_from_yield(&terms, ytm).unwrap();
                        if clean <= 0.0 {
                            continue;
                        }
                        let solved_ytm = yield_from_price(&terms, clean).unwrap();
                        assert_abs_close(
                            solved_ytm,
                            ytm,
                            1e-9,
                            &format!(
                                "roundtrip dc={day_count:?} comp={compounding:?} mat={maturity} c={coupon} y={ytm}"
                            ),
                        );

                        let from_y = valuate_from_yield(&terms, ytm).unwrap();
                        let from_p = valuate_from_price(&terms, clean).unwrap();
                        assert_abs_close(from_p.ytm_percent, from_y.ytm_percent, 1e-9, "val ytm");
                        assert_abs_close(from_p.clean_price, from_y.clean_price, 1e-9, "val clean");
                        assert_abs_close(
                            from_p.dirty_price,
                            from_p.clean_price + from_p.accrued_interest,
                            1e-12,
                            "dirty = clean + ai",
                        );
                        assert_rel_close(
                            from_p.modified_duration,
                            from_y.modified_duration,
                            1e-8,
                            "val mod dur",
                        );
                        assert_rel_close(from_p.convexity, from_y.convexity, 1e-8, "val conv");
                        assert_rel_close(from_p.dv01, from_y.dv01, 1e-8, "val dv01");
                    }
                }
            }
        }
    }
}

#[test]
fn modified_duration_convexity_and_dv01_match_finite_differences() {
    let cases = [
        (5.0, 10.0, Compounding::SemiAnnual, 4.5),
        (6.0, 7.35, Compounding::SemiAnnual, 5.2),
        (4.25, 5.0, Compounding::Annual, 6.0),
        (3.75, 3.6, Compounding::Quarterly, 4.1),
        (0.0, 8.25, Compounding::SemiAnnual, 4.8),
        (2.0, 4.5, Compounding::Annual, -0.35),
    ];

    for (coupon, years, compounding, ytm_pct) in cases {
        let terms = BondTerms::from_years(100_000.0, coupon, years, compounding, DayCount::ActAct);

        let val = valuate_from_yield(&terms, ytm_pct).unwrap();
        let m = compounding.periods_per_year();
        let r = (ytm_pct / 100.0) / m;

        // Exact analytical identities.
        assert_abs_close(
            val.macaulay_duration,
            macaulay_duration(&terms, ytm_pct).unwrap(),
            1e-12,
            "mac fn parity",
        );
        assert_abs_close(
            val.modified_duration,
            modified_duration(&terms, ytm_pct).unwrap(),
            1e-12,
            "mod fn parity",
        );
        assert_abs_close(
            val.convexity,
            convexity(&terms, ytm_pct).unwrap(),
            1e-12,
            "conv fn parity",
        );
        assert_abs_close(
            val.dv01,
            dv01(&terms, ytm_pct).unwrap(),
            1e-12,
            "dv01 fn parity",
        );
        assert_abs_close(
            val.modified_duration,
            val.macaulay_duration / (1.0 + r),
            1e-12,
            "mod = mac / (1 + y/m)",
        );
        assert_abs_close(
            val.dv01,
            val.modified_duration * val.dirty_price / 10_000.0,
            1e-12,
            "dv01 = mod * dirty / 10000",
        );

        // Zero-coupon closed-form check: Macaulay duration equals maturity exactly.
        if coupon == 0.0 {
            assert_abs_close(val.macaulay_duration, years, 1e-12, "zero-coupon mac == T");
            assert_abs_close(
                val.convexity,
                years * (years + 1.0 / m) / ((1.0 + r) * (1.0 + r)),
                1e-12,
                "zero-coupon convexity",
            );
        }

        // Central finite-difference verification against price_from_yield (h = 1e-4 decimal = 1 bp).
        let h_dec = 1e-4_f64;
        let h_pct = h_dec * 100.0; // 0.01% = 1 bp
        let p_up = price_from_yield(&terms, ytm_pct + h_pct).unwrap();
        let p_mid = price_from_yield(&terms, ytm_pct).unwrap();
        let p_dn = price_from_yield(&terms, ytm_pct - h_pct).unwrap();

        let fd_mod_dur = -(p_up - p_dn) / (2.0 * h_dec * val.dirty_price);
        let fd_convexity = (p_up - 2.0 * p_mid + p_dn) / (h_dec * h_dec * val.dirty_price);
        let fd_dv01 = (p_dn - p_up) / 2.0;

        assert_rel_close(
            val.modified_duration,
            fd_mod_dur,
            1e-5,
            "fd modified_duration",
        );
        assert_rel_close(val.convexity, fd_convexity, 1e-4, "fd convexity");
        assert_rel_close(val.dv01, fd_dv01, 1e-5, "fd dv01");
    }
}

fn dated(
    coupon: f64,
    settle: &str,
    maturity: &str,
    day_count: DayCount,
    end_of_month: bool,
) -> BondTerms {
    BondTerms::from_dates(
        100_000.0,
        coupon,
        BondDate::parse(settle).unwrap(),
        BondDate::parse(maturity).unwrap(),
        Compounding::SemiAnnual,
        day_count,
        end_of_month,
    )
    .unwrap()
}

#[test]
fn dated_terms_follow_calendar_coupon_dates() {
    let at_zero_yield = |settle: &str, maturity: &str, day_count: DayCount, end_of_month: bool| {
        valuate_from_yield(&dated(6.0, settle, maturity, day_count, end_of_month), 0.0).unwrap()
    };

    // Settling on a Jan/Jul coupon date: one coupon left and nothing accrued, although
    // Act/365 counts the 184-day period as more than half a year.
    let on_coupon = at_zero_yield("2026-07-01", "2027-01-01", DayCount::Act365, false);
    assert_abs_close(on_coupon.accrued_interest, 0.0, 1e-12, "on-coupon accrued");
    assert_abs_close(on_coupon.dirty_price, 103.0, 1e-12, "on-coupon dirty");

    // Mid-period: accrual is 92 of the 184 days between the bracketing coupon dates.
    let mid = at_zero_yield("2026-10-01", "2027-01-01", DayCount::ActAct, false);
    assert_abs_close(mid.accrued_interest, 1.5, 1e-12, "mid-period accrued");
    assert_abs_close(mid.dirty_price, 103.0, 1e-12, "mid-period dirty");

    // Each coupon date steps back from maturity, so an Aug 31 bond pays on 2026-08-31,
    // not on the 28th carried over from February: one day of a 181-day period.
    let month_end = at_zero_yield("2026-09-01", "2027-08-31", DayCount::ActAct, false);
    assert_abs_close(
        month_end.accrued_interest,
        3.0 / 181.0,
        1e-12,
        "month-end accrued",
    );
    assert_abs_close(month_end.dirty_price, 106.0, 1e-12, "month-end dirty");

    // 30/360 does not add up across settlement when the next coupon falls on the 31st, so
    // accrual counts from the previous coupon date: 75 of 180 days since 2026-09-30.
    let thirty_360 = at_zero_yield("2026-12-15", "2027-03-31", DayCount::Thirty360, false);
    assert_abs_close(thirty_360.accrued_interest, 1.25, 1e-12, "30/360 accrued");

    // A maturity on a month's last day does not make the bond end-of-month. Paying on the
    // 28th, 2026-08-29 is one day into a 184-day period; paying on month ends, it is 182 days
    // into the period from 2026-02-28 to 2026-08-31.
    let on_28th = at_zero_yield("2026-08-29", "2027-02-28", DayCount::ActAct, false);
    assert_abs_close(on_28th.accrued_interest, 3.0 / 184.0, 1e-12, "28th accrued");
    let month_ends = at_zero_yield("2026-08-29", "2027-02-28", DayCount::ActAct, true);
    assert_abs_close(
        month_ends.accrued_interest,
        3.0 * 182.0 / 184.0,
        1e-12,
        "end-of-month accrued",
    );
    // The flag needs a month-end maturity: 2027-06-15 would otherwise pay its last coupon on
    // 2027-06-30.
    assert_eq!(
        BondTerms::from_dates(
            100_000.0,
            6.0,
            BondDate::parse("2027-01-10").unwrap(),
            BondDate::parse("2027-06-15").unwrap(),
            Compounding::SemiAnnual,
            DayCount::ActAct,
            true,
        ),
        Err(BondError::InvalidTerms)
    );
    // Paying on the 30th, 2026-12-30 is a coupon date.
    let on_30th = at_zero_yield("2026-12-30", "2027-06-30", DayCount::ActAct, false);
    assert_abs_close(on_30th.accrued_interest, 0.0, 1e-12, "30th accrued");
}

#[test]
fn dated_accrued_interest_follows_each_day_count() {
    // 5% semiannual, 92 days (30/360: 90) into the period from 2026-07-01 to 2027-01-01.
    for (day_count, expected) in [
        (DayCount::Act360, 5.0 * 92.0 / 360.0),
        (DayCount::Act365, 5.0 * 92.0 / 365.0),
        (DayCount::ActAct, 2.5 * 92.0 / 184.0),
        (DayCount::Thirty360, 2.5 * 90.0 / 180.0),
    ] {
        let v = valuate_from_yield(
            &dated(5.0, "2026-10-01", "2031-01-01", day_count, false),
            4.5,
        )
        .unwrap();
        assert_abs_close(
            v.accrued_interest,
            expected,
            1e-12,
            &format!("{day_count:?} accrued"),
        );
        assert_abs_close(
            v.dirty_price,
            v.clean_price + v.accrued_interest,
            1e-12,
            &format!("{day_count:?} dirty = clean + ai"),
        );
    }
}

#[test]
fn accrued_interest_g_spread_and_estimated_principal() {
    // Exact coupon dates have zero accrued interest.
    assert_abs_close(
        accrued_interest(6.0, 2.0, Compounding::SemiAnnual),
        0.0,
        1e-12,
        "ai exact",
    );
    assert_abs_close(
        accrued_interest(6.0, 2.5, Compounding::SemiAnnual),
        0.0,
        1e-12,
        "ai half",
    );
    // Mid-period elapsed fractions.
    assert_abs_close(
        accrued_interest(6.0, 2.25, Compounding::SemiAnnual),
        1.5,
        1e-12,
        "ai semi half-elapsed",
    );
    assert_abs_close(
        accrued_interest(4.0, 1.75, Compounding::Annual),
        1.0,
        1e-12,
        "ai annual quarter-elapsed",
    );
    assert_abs_close(
        accrued_interest(8.0, 1.125, Compounding::Quarterly),
        1.0,
        1e-12,
        "ai quarterly half-elapsed",
    );
    // Degenerate inputs return 0.0 safely.
    assert_eq!(accrued_interest(0.0, 2.25, Compounding::SemiAnnual), 0.0);
    assert_eq!(accrued_interest(-5.0, 2.25, Compounding::SemiAnnual), 0.0);
    assert_eq!(accrued_interest(5.0, 0.0, Compounding::SemiAnnual), 0.0);
    assert_eq!(accrued_interest(5.0, -1.0, Compounding::SemiAnnual), 0.0);
    assert_eq!(
        accrued_interest(f64::NAN, 2.25, Compounding::SemiAnnual),
        0.0
    );

    // G-spread in bps.
    assert_abs_close(g_spread_bps(5.45, 4.20), 125.0, 1e-10, "positive g-spread");
    assert_abs_close(g_spread_bps(3.95, 4.20), -25.0, 1e-10, "negative g-spread");
    assert_eq!(g_spread_bps(4.20, 4.20), 0.0);

    // Estimated principal.
    assert_abs_close(
        estimated_principal(200_000.0, 98.5),
        197_000.0,
        1e-9,
        "principal",
    );
}

#[test]
fn closed_form_very_long_maturity_matches_perpetuity_and_direct_boundary() {
    // 1000.5 years quarterly = 4002 periods (> DIRECT_SUM_MAX_PERIODS) vs 999.5 years (3998 periods).
    let long_direct = BondTerms::from_years(
        100_000.0,
        6.0,
        999.5,
        Compounding::Quarterly,
        DayCount::Act365,
    );
    let long_closed = BondTerms::from_years(
        100_000.0,
        6.0,
        1000.5,
        Compounding::Quarterly,
        DayCount::Act365,
    );
    let v_direct = valuate_from_yield(&long_direct, 5.0).unwrap();
    let v_closed = valuate_from_yield(&long_closed, 5.0).unwrap();
    // At 5% yield over 1000 years, price converges to perpetuity c/r = 6/5 * 100 = 120.
    assert_abs_close(v_direct.clean_price, 120.0, 1e-9, "direct perpetuity limit");
    assert_abs_close(v_closed.clean_price, 120.0, 1e-9, "closed perpetuity limit");
    assert_rel_close(
        v_closed.modified_duration,
        v_direct.modified_duration,
        1e-9,
        "closed vs direct mod dur",
    );
    assert_rel_close(
        v_closed.convexity,
        v_direct.convexity,
        1e-9,
        "closed vs direct convexity",
    );
    // Zero-yield path in closed form (K > 4000, r == 0).
    let v_zero_y = valuate_from_yield(&long_closed, 0.0).unwrap();
    assert_abs_close(
        v_zero_y.clean_price,
        100.0 + 4002.0 * (6.0 / 4.0),
        1e-7,
        "closed zero yield",
    );
}

#[test]
fn bond_errors_cover_all_invalid_inputs_and_implement_std_error() {
    let valid = BondTerms::from_years(
        100_000.0,
        5.0,
        5.0,
        Compounding::SemiAnnual,
        DayCount::Act365,
    );

    // InvalidTerms
    assert_eq!(
        price_from_yield(
            &BondTerms {
                face_value: 0.0,
                ..valid
            },
            5.0
        ),
        Err(BondError::InvalidTerms)
    );
    assert_eq!(
        price_from_yield(
            &BondTerms {
                coupon_rate_percent: -1.0,
                ..valid
            },
            5.0
        ),
        Err(BondError::InvalidTerms)
    );
    assert_eq!(
        price_from_yield(
            &BondTerms {
                years_to_maturity: f64::NAN,
                ..valid
            },
            5.0
        ),
        Err(BondError::InvalidTerms)
    );
    assert_eq!(
        BondTerms::from_dates(
            100_000.0,
            5.0,
            BondDate {
                year: 2025,
                month: 2,
                day: 30
            },
            BondDate::parse("2030-01-01").unwrap(),
            Compounding::SemiAnnual,
            DayCount::Act365,
            false,
        ),
        Err(BondError::InvalidTerms)
    );

    // NonPositiveTime
    assert_eq!(
        price_from_yield(
            &BondTerms {
                years_to_maturity: 0.0,
                ..valid
            },
            5.0
        ),
        Err(BondError::NonPositiveTime)
    );
    assert_eq!(
        price_from_yield(
            &BondTerms {
                years_to_maturity: -2.0,
                ..valid
            },
            5.0
        ),
        Err(BondError::NonPositiveTime)
    );
    assert_eq!(
        BondTerms::from_dates(
            100_000.0,
            5.0,
            BondDate::parse("2030-01-01").unwrap(),
            BondDate::parse("2030-01-01").unwrap(),
            Compounding::SemiAnnual,
            DayCount::Act365,
            false,
        ),
        Err(BondError::NonPositiveTime)
    );

    // InvalidPrice
    assert_eq!(yield_from_price(&valid, 0.0), Err(BondError::InvalidPrice));
    assert_eq!(
        yield_from_price(&valid, -50.0),
        Err(BondError::InvalidPrice)
    );
    assert_eq!(
        yield_from_price(&valid, f64::INFINITY),
        Err(BondError::InvalidPrice)
    );

    // InvalidYield (r <= -1.0 -> ytm <= -200% for SemiAnnual, <= -100% for Annual).
    assert_eq!(
        price_from_yield(&valid, -200.0),
        Err(BondError::InvalidYield)
    );
    assert_eq!(
        price_from_yield(&valid, -250.0),
        Err(BondError::InvalidYield)
    );
    assert_eq!(
        price_from_yield(&valid, f64::NAN),
        Err(BondError::InvalidYield)
    );
    assert_eq!(
        price_from_yield(
            &BondTerms {
                compounding: Compounding::Annual,
                ..valid
            },
            -100.0
        ),
        Err(BondError::InvalidYield)
    );

    // ConvergenceFailed (astronomical price that cannot be bracketed in finite f64).
    assert_eq!(
        yield_from_price(&valid, 1e308),
        Err(BondError::ConvergenceFailed)
    );

    // Display + Error trait coverage on every variant.
    for err in [
        BondError::InvalidTerms,
        BondError::NonPositiveTime,
        BondError::InvalidPrice,
        BondError::InvalidYield,
        BondError::ConvergenceFailed,
    ] {
        let dyn_err: &dyn Error = &err;
        assert!(!dyn_err.to_string().is_empty());
    }
}
