use fin_ui::core::options::{
    Greeks, Instrument, Leg, OpenContracts, OptionKind, black_scholes, gamma_exposure, gamma_flip,
    max_pain, payoff_at_expiry, probability_of_profit, strategy_summary, strategy_value_now,
};
use fin_ui::core::warrants::{
    DistanceBucket, Horizon, PayoffTerms, RiskPoint, Scenario, WarrantKind, distance_buckets,
    implied_settlement_level, is_called_at, is_payoff_computable, max_residual_value, median,
    points_per_percent, scenario, value_at, warrant_break_even,
};

fn assert_rel_close(actual: f64, expected: f64, rel_tol: f64, label: &str) {
    assert!(actual.is_finite(), "{label}: non-finite actual {actual}");
    let scale = expected.abs().max(1e-12);
    let err = (actual - expected).abs() / scale;
    assert!(
        err <= rel_tol,
        "{label}: expected {expected:.15}, got {actual:.15} (rel err {err:.3e} > {rel_tol:.1e})"
    );
}

fn assert_abs_close(actual: f64, expected: f64, abs_tol: f64, label: &str) {
    assert!(actual.is_finite(), "{label}: non-finite actual {actual}");
    let diff = (actual - expected).abs();
    assert!(
        diff <= abs_tol,
        "{label}: expected {expected:.15}, got {actual:.15} (diff {diff:.3e} > {abs_tol:.1e})"
    );
}

fn assert_greeks_close(actual: Greeks, expected: Greeks, label: &str) {
    let tol = 1e-9;
    assert_rel_close(actual.price, expected.price, tol, &format!("{label}.price"));
    assert_rel_close(actual.delta, expected.delta, tol, &format!("{label}.delta"));
    assert_rel_close(actual.gamma, expected.gamma, tol, &format!("{label}.gamma"));
    assert_rel_close(actual.theta, expected.theta, tol, &format!("{label}.theta"));
    assert_rel_close(actual.vega, expected.vega, tol, &format!("{label}.vega"));
    assert_rel_close(actual.rho, expected.rho, tol, &format!("{label}.rho"));
}

#[test]
fn gamma_exposure_signs_calls_and_puts_and_flips_between_them() {
    let open = |kind, strike| OpenContracts {
        kind,
        strike,
        years: 0.5,
        vol: 0.25,
        units: 1000.0,
    };
    // The golden gamma below, 0.0225435 a unit, over 1000 units at 100: 1% is 1, so 22.5435 of delta, worth 2254.35.
    let call = gamma_exposure(&open(OptionKind::Call, 105.0), 100.0, 0.05, 0.0).unwrap();
    assert_rel_close(call, 2_254.352_291_851_137, 1e-9, "call");
    let put = gamma_exposure(&open(OptionKind::Put, 105.0), 100.0, 0.05, 0.0).unwrap();
    assert_rel_close(put, -call, 1e-9, "put");
    let expired = OpenContracts {
        years: 0.0,
        ..open(OptionKind::Call, 105.0)
    };
    assert_eq!(gamma_exposure(&expired, 100.0, 0.05, 0.0), None);

    // Puts weigh below, calls above: negative under the flip and positive over it.
    let book = [open(OptionKind::Put, 90.0), open(OptionKind::Call, 110.0)];
    let net = |spot: f64| -> f64 {
        book.iter()
            .map(|c| gamma_exposure(c, spot, 0.05, 0.0).unwrap())
            .sum()
    };
    let flip = gamma_flip(&book, 104.0, 0.05, 0.0).unwrap();
    assert!(90.0 < flip && flip < 110.0);
    assert!(net(flip - 0.01) < 0.0 && net(flip + 0.01) > 0.0);
    assert_eq!(gamma_flip(&book[1..], 104.0, 0.05, 0.0), None);

    // A put and a call that cancel exactly at the spot flip there; ones that cancel everywhere never do.
    let each = |c: &OpenContracts| gamma_exposure(c, 100.0, 0.0, 0.0).unwrap();
    let mut even = book;
    even[0].units *= -each(&book[1]) / each(&book[0]);
    let sum = each(&even[0]) + each(&even[1]);
    let at_spot = gamma_flip(&even, 100.0, 0.0, 0.0).unwrap();
    assert!(sum.abs() < 1e-9 && (at_spot - 100.0).abs() < 1e-6);
    let flat = [open(OptionKind::Put, 100.0), open(OptionKind::Call, 100.0)];
    assert_eq!(gamma_flip(&flat, 100.0, 0.0, 0.0), None);
}

#[test]
fn black_scholes_matches_scipy_goldens_and_parity() {
    // Golden values generated with scipy.stats.norm (S=100, K=105, T=0.5, vol=0.25, r=0.05, q=0).
    let call_no_div = black_scholes(OptionKind::Call, 100.0, 105.0, 0.5, 0.25, 0.05, 0.0).unwrap();
    assert_greeks_close(
        call_no_div,
        Greeks {
            price: 5.988_490_420_966_428_5,
            delta: 0.481_579_747_684_630_63,
            gamma: 0.022_543_522_918_511_368,
            theta: -0.025_077_603_094_272_97,
            vega: 0.281_794_036_481_392_1,
            rho: 0.210_847_421_737_483_16,
        },
        "call_no_div",
    );

    let put_no_div = black_scholes(OptionKind::Put, 100.0, 105.0, 0.5, 0.25, 0.05, 0.0).unwrap();
    assert_greeks_close(
        put_no_div,
        Greeks {
            price: 8.396_031_183_941_346,
            delta: -0.518_420_252_315_369_4,
            gamma: 0.022_543_522_918_511_368,
            theta: -0.011_049_172_852_769_558,
            vega: 0.281_794_036_481_392_1,
            rho: -0.301_190_282_077_391_4,
        },
        "put_no_div",
    );

    // Put-call parity without dividend yield: C - P = S - K * exp(-r * T).
    assert_abs_close(
        call_no_div.price - put_no_div.price,
        100.0 - 105.0 * (-0.05_f64 * 0.5).exp(),
        1e-12,
        "parity_no_div",
    );

    // Golden values with dividend yield (S=120, K=115, T=0.75, vol=0.30, r=0.04, q=0.025).
    let call_div = black_scholes(OptionKind::Call, 120.0, 115.0, 0.75, 0.30, 0.04, 0.025).unwrap();
    assert_greeks_close(
        call_div,
        Greeks {
            price: 15.190_362_528_709_258,
            delta: 0.620_209_368_739_017_4,
            gamma: 0.011_865_067_469_579_785,
            theta: -0.022_458_427_624_300_17,
            vega: 0.384_428_186_014_384_94,
            rho: 0.444_260_712_899_796_2,
        },
        "call_div",
    );

    let put_div = black_scholes(OptionKind::Put, 120.0, 115.0, 0.75, 0.30, 0.04, 0.025).unwrap();
    assert_greeks_close(
        put_div,
        Greeks {
            price: 9.020_636_357_054_45,
            delta: -0.361_215_319_008_759_75,
            gamma: 0.011_865_067_469_579_785,
            theta: -0.018_294_659_429_560_97,
            vega: 0.384_428_186_014_384_94,
            rho: -0.392_748_559_785_792_1,
        },
        "put_div",
    );

    // Put-call parity with continuous dividend yield: C - P = S * exp(-q * T) - K * exp(-r * T).
    assert_abs_close(
        call_div.price - put_div.price,
        120.0 * (-0.025_f64 * 0.75).exp() - 115.0 * (-0.04_f64 * 0.75).exp(),
        1e-12,
        "parity_div",
    );
}

#[test]
fn black_scholes_rejects_invalid_inputs() {
    assert!(black_scholes(OptionKind::Call, 0.0, 100.0, 1.0, 0.2, 0.05, 0.0).is_none());
    assert!(black_scholes(OptionKind::Call, 100.0, -5.0, 1.0, 0.2, 0.05, 0.0).is_none());
    assert!(black_scholes(OptionKind::Call, 100.0, 100.0, 0.0, 0.2, 0.05, 0.0).is_none());
    assert!(black_scholes(OptionKind::Call, 100.0, 100.0, 1.0, 0.0, 0.05, 0.0).is_none());
    assert!(black_scholes(OptionKind::Call, 100.0, 100.0, 1.0, 0.2, f64::NAN, 0.0).is_none());
    assert!(
        black_scholes(
            OptionKind::Call,
            100.0,
            100.0,
            1.0,
            0.2,
            0.05,
            f64::INFINITY
        )
        .is_none()
    );
}

#[test]
fn max_pain_finds_minimum_breaks_ties_low_and_validates_slices() {
    // At K=90: put pain = 100*10 + 300*20 = 7000
    // At K=100: call pain = 200*10 = 2000; put pain = 300*10 = 3000 -> total 5000
    // At K=110: call pain = 200*20 + 250*10 = 6500
    let strikes = [90.0, 100.0, 110.0];
    let calls = [200.0, 250.0, 100.0];
    let puts = [50.0, 100.0, 300.0];
    assert_eq!(max_pain(&strikes, &calls, &puts), Some(100.0));

    // Symmetric tie between 100 and 110 (both have pain = 100): lowest strike wins even unsorted.
    assert_eq!(
        max_pain(&[110.0, 100.0], &[0.0, 10.0], &[10.0, 0.0]),
        Some(100.0)
    );

    assert_eq!(max_pain(&[], &[], &[]), None);
    assert_eq!(max_pain(&[100.0, 110.0], &[10.0], &[10.0, 20.0]), None);
    assert_eq!(max_pain(&[100.0, 110.0], &[10.0, 20.0], &[10.0]), None);
}

fn opt_leg(kind: OptionKind, strike: f64, quantity: f64, price: f64) -> Leg {
    Leg {
        instrument: Instrument::Option { kind, strike },
        quantity,
        price,
        vol: Some(0.25),
    }
}

#[test]
fn strategies_payoff_summary_value_now_and_pop() {
    let mult = 100.0;
    let tiny_t = 1e-7;

    // 1) Long call: +1 100C @ 5
    let long_call = [opt_leg(OptionKind::Call, 100.0, 1.0, 5.0)];
    assert_abs_close(
        payoff_at_expiry(&long_call, mult, 90.0),
        -500.0,
        1e-9,
        "lc 90",
    );
    assert_abs_close(
        payoff_at_expiry(&long_call, mult, 105.0),
        0.0,
        1e-9,
        "lc 105",
    );
    assert_abs_close(
        payoff_at_expiry(&long_call, mult, 120.0),
        1500.0,
        1e-9,
        "lc 120",
    );
    let lc_sum = strategy_summary(&long_call, mult);
    assert_eq!(lc_sum.max_profit, None);
    assert_eq!(lc_sum.max_loss, Some(500.0));
    assert_eq!(lc_sum.breakevens, vec![105.0]);
    assert_abs_close(
        strategy_value_now(&long_call, mult, 112.0, tiny_t, 0.05).unwrap(),
        payoff_at_expiry(&long_call, mult, 112.0),
        1e-3,
        "lc now near expiry",
    );
    // Missing vol -> None.
    let no_vol = [Leg {
        vol: None,
        ..long_call[0]
    }];
    assert_eq!(strategy_value_now(&no_vol, mult, 100.0, 0.5, 0.05), None);
    // PoP against scipy closed form N(d2) at BE=105 (S=100, T=0.5, vol=0.25, r=0.05).
    assert_rel_close(
        probability_of_profit(&long_call, mult, 100.0, 0.5, 0.25, 0.05).unwrap(),
        0.411_781_046_916_255_17,
        1e-9,
        "lc pop",
    );
    // Short call exercises unbounded max_loss (tail_slope < 0) and complements long call PoP.
    let short_call = [opt_leg(OptionKind::Call, 100.0, -1.0, 5.0)];
    let sc_sum = strategy_summary(&short_call, mult);
    assert_eq!(sc_sum.max_profit, Some(500.0));
    assert_eq!(sc_sum.max_loss, None);
    assert_eq!(sc_sum.breakevens, vec![105.0]);
    assert_abs_close(
        probability_of_profit(&long_call, mult, 100.0, 0.5, 0.25, 0.05).unwrap()
            + probability_of_profit(&short_call, mult, 100.0, 0.5, 0.25, 0.05).unwrap(),
        1.0,
        1e-12,
        "lc + sc pop complement",
    );
    assert_eq!(
        probability_of_profit(&long_call, mult, 0.0, 0.5, 0.25, 0.05),
        None
    );
    assert_eq!(
        probability_of_profit(&long_call, mult, 100.0, 0.0, 0.25, 0.05),
        None
    );
    assert_eq!(
        probability_of_profit(&long_call, mult, 100.0, 0.5, -0.1, 0.05),
        None
    );

    // 2) Short put: -1 100P @ 5
    let short_put = [opt_leg(OptionKind::Put, 100.0, -1.0, 5.0)];
    assert_abs_close(
        payoff_at_expiry(&short_put, mult, 0.0),
        -9500.0,
        1e-9,
        "sp 0",
    );
    assert_abs_close(payoff_at_expiry(&short_put, mult, 95.0), 0.0, 1e-9, "sp 95");
    assert_abs_close(
        payoff_at_expiry(&short_put, mult, 110.0),
        500.0,
        1e-9,
        "sp 110",
    );
    let sp_sum = strategy_summary(&short_put, mult);
    assert_eq!(sp_sum.max_profit, Some(500.0));
    assert_eq!(sp_sum.max_loss, Some(9500.0));
    assert_eq!(sp_sum.breakevens, vec![95.0]);
    assert_abs_close(
        strategy_value_now(&short_put, mult, 92.0, tiny_t, 0.05).unwrap(),
        payoff_at_expiry(&short_put, mult, 92.0),
        1e-3,
        "sp now near expiry",
    );

    // 3) Bull call spread: +1 100C @ 6, -1 110C @ 2 (debit 4)
    let bull_call = [
        opt_leg(OptionKind::Call, 100.0, 1.0, 6.0),
        opt_leg(OptionKind::Call, 110.0, -1.0, 2.0),
    ];
    assert_abs_close(
        payoff_at_expiry(&bull_call, mult, 95.0),
        -400.0,
        1e-9,
        "bcs 95",
    );
    assert_abs_close(
        payoff_at_expiry(&bull_call, mult, 104.0),
        0.0,
        1e-9,
        "bcs 104",
    );
    assert_abs_close(
        payoff_at_expiry(&bull_call, mult, 120.0),
        600.0,
        1e-9,
        "bcs 120",
    );
    let bcs_sum = strategy_summary(&bull_call, mult);
    assert_eq!(bcs_sum.max_profit, Some(600.0));
    assert_eq!(bcs_sum.max_loss, Some(400.0));
    assert_eq!(bcs_sum.breakevens, vec![104.0]);
    assert_abs_close(
        strategy_value_now(&bull_call, mult, 106.0, tiny_t, 0.05).unwrap(),
        payoff_at_expiry(&bull_call, mult, 106.0),
        1e-3,
        "bcs now near expiry",
    );

    // 4) Iron condor: +1 90P @ 1, -1 95P @ 3, -1 105C @ 3, +1 110C @ 1 (net credit 4)
    let iron_condor = [
        opt_leg(OptionKind::Put, 90.0, 1.0, 1.0),
        opt_leg(OptionKind::Put, 95.0, -1.0, 3.0),
        opt_leg(OptionKind::Call, 105.0, -1.0, 3.0),
        opt_leg(OptionKind::Call, 110.0, 1.0, 1.0),
    ];
    assert_abs_close(
        payoff_at_expiry(&iron_condor, mult, 85.0),
        -100.0,
        1e-9,
        "ic 85",
    );
    assert_abs_close(
        payoff_at_expiry(&iron_condor, mult, 100.0),
        400.0,
        1e-9,
        "ic 100",
    );
    assert_abs_close(
        payoff_at_expiry(&iron_condor, mult, 120.0),
        -100.0,
        1e-9,
        "ic 120",
    );
    let ic_sum = strategy_summary(&iron_condor, mult);
    assert_eq!(ic_sum.max_profit, Some(400.0));
    assert_eq!(ic_sum.max_loss, Some(100.0));
    assert_eq!(ic_sum.breakevens, vec![91.0, 109.0]);
    assert_abs_close(
        strategy_value_now(&iron_condor, mult, 100.0, tiny_t, 0.05).unwrap(),
        payoff_at_expiry(&iron_condor, mult, 100.0),
        1e-3,
        "ic now near expiry",
    );
    assert_rel_close(
        probability_of_profit(&iron_condor, mult, 100.0, 0.5, 0.25, 0.05).unwrap(),
        0.389_265_284_983_706_6,
        1e-9,
        "ic pop",
    );

    // 5) Covered call: +1 underlying @ 100 (100 shares via multiplier), -1 105C @ 2
    let covered_call = [
        Leg {
            instrument: Instrument::Underlying,
            quantity: 1.0,
            price: 100.0,
            vol: None,
        },
        opt_leg(OptionKind::Call, 105.0, -1.0, 2.0),
    ];
    assert_abs_close(
        payoff_at_expiry(&covered_call, mult, 98.0),
        0.0,
        1e-9,
        "cc 98",
    );
    assert_abs_close(
        payoff_at_expiry(&covered_call, mult, 100.0),
        200.0,
        1e-9,
        "cc 100",
    );
    assert_abs_close(
        payoff_at_expiry(&covered_call, mult, 115.0),
        700.0,
        1e-9,
        "cc 115",
    );
    let cc_sum = strategy_summary(&covered_call, mult);
    assert_eq!(cc_sum.max_profit, Some(700.0));
    assert_eq!(cc_sum.max_loss, Some(9800.0));
    assert_eq!(cc_sum.breakevens, vec![98.0]);
    assert_abs_close(
        strategy_value_now(&covered_call, mult, 102.0, tiny_t, 0.05).unwrap(),
        payoff_at_expiry(&covered_call, mult, 102.0),
        1e-3,
        "cc now near expiry",
    );

    // 6) Long straddle: +1 100C @ 4, +1 100P @ 3 (debit 7)
    let straddle = [
        opt_leg(OptionKind::Call, 100.0, 1.0, 4.0),
        opt_leg(OptionKind::Put, 100.0, 1.0, 3.0),
    ];
    assert_abs_close(
        payoff_at_expiry(&straddle, mult, 90.0),
        300.0,
        1e-9,
        "straddle 90",
    );
    assert_abs_close(
        payoff_at_expiry(&straddle, mult, 100.0),
        -700.0,
        1e-9,
        "straddle 100",
    );
    assert_abs_close(
        payoff_at_expiry(&straddle, mult, 112.0),
        500.0,
        1e-9,
        "straddle 112",
    );
    let st_sum = strategy_summary(&straddle, mult);
    assert_eq!(st_sum.max_profit, None);
    assert_eq!(st_sum.max_loss, Some(700.0));
    assert_eq!(st_sum.breakevens, vec![93.0, 107.0]);
    assert_abs_close(
        strategy_value_now(&straddle, mult, 108.0, tiny_t, 0.05).unwrap(),
        payoff_at_expiry(&straddle, mult, 108.0),
        1e-3,
        "straddle now near expiry",
    );
    assert_rel_close(
        probability_of_profit(&straddle, mult, 100.0, 0.5, 0.25, 0.05).unwrap(),
        0.692_295_889_341_406_3,
        1e-9,
        "straddle pop",
    );
}

#[test]
fn warrants_match_aiphabee_ts_goldens() {
    // Golden outputs captured directly from aiphabee's derivative-payoff-model.ts via bun.
    let bull = PayoffTerms {
        kind: WarrantKind::BullCbbc,
        price: 0.034,
        strike: 22_000.0,
        call_level: Some(22_100.0),
        entitlement: 0.0001,
        underlying_price: 22_351.86,
    };
    let bear = PayoffTerms {
        kind: WarrantKind::BearCbbc,
        price: 0.047,
        strike: 22_900.0,
        call_level: Some(22_800.0),
        entitlement: 0.0001,
        underlying_price: 22_351.86,
    };
    let call_w = PayoffTerms {
        kind: WarrantKind::CallWarrant,
        price: 0.058,
        strike: 408.0,
        call_level: None,
        entitlement: 0.005,
        underlying_price: 339.2,
    };
    let put_w = PayoffTerms {
        kind: WarrantKind::PutWarrant,
        price: 0.12,
        strike: 300.0,
        call_level: None,
        entitlement: 0.01,
        underlying_price: 339.2,
    };

    assert!(is_payoff_computable(&bull));
    assert!(!is_payoff_computable(&PayoffTerms {
        call_level: None,
        ..bull
    }));
    assert!(!is_payoff_computable(&PayoffTerms { price: 0.0, ..bull }));
    assert!(is_payoff_computable(&call_w));
    assert!(is_payoff_computable(&put_w));

    assert!(is_called_at(&bull, 22_100.0));
    assert!(!is_called_at(&bull, 22_100.01));
    assert!(is_called_at(&bear, 22_800.0));
    assert!(!is_called_at(&bear, 22_799.99));
    assert!(!is_called_at(&call_w, 0.0));

    assert_abs_close(max_residual_value(&bull), 0.01, 1e-12, "bull residual");
    assert_abs_close(max_residual_value(&bear), 0.01, 1e-12, "bear residual");
    assert_abs_close(
        max_residual_value(&call_w),
        0.0,
        1e-12,
        "call warrant residual",
    );

    assert_abs_close(
        value_at(&bull, 22_551.86, Horizon::Now).unwrap(),
        0.054_000_000_000_000_006,
        1e-12,
        "bull value now",
    );
    assert_abs_close(
        value_at(&bull, 22_551.86, Horizon::Expiry).unwrap(),
        0.054_000_000_000_000_006,
        1e-12,
        "bull value expiry",
    );
    assert_abs_close(
        value_at(&bull, 21_000.0, Horizon::Now).unwrap(),
        0.0,
        1e-12,
        "bull value floor",
    );
    assert_abs_close(
        value_at(&bear, 22_151.86, Horizon::Now).unwrap(),
        0.067,
        1e-12,
        "bear value now",
    );
    assert_abs_close(
        value_at(&call_w, 430.0, Horizon::Expiry).unwrap(),
        0.11,
        1e-12,
        "call warrant itm",
    );
    assert_abs_close(
        value_at(&call_w, 400.0, Horizon::Expiry).unwrap(),
        0.0,
        1e-12,
        "call warrant otm",
    );
    assert_eq!(value_at(&call_w, 430.0, Horizon::Now), None);
    assert_abs_close(
        value_at(&put_w, 280.0, Horizon::Expiry).unwrap(),
        0.2,
        1e-12,
        "put warrant itm",
    );
    assert_abs_close(
        value_at(&put_w, 310.0, Horizon::Expiry).unwrap(),
        0.0,
        1e-12,
        "put warrant otm",
    );
    assert_eq!(value_at(&put_w, 280.0, Horizon::Now), None);

    match scenario(&bull, 1.0) {
        Scenario::Live {
            underlying,
            value,
            pnl_percent,
        } => {
            assert_abs_close(underlying, 22_575.378_6, 1e-10, "bull +1% u");
            assert_abs_close(value, 0.056_351_859_999_999_95, 1e-12, "bull +1% v");
            assert_abs_close(pnl_percent, 65.740_764_705_882_2, 1e-10, "bull +1% pnl");
        }
        other => panic!("expected live bull +1%, got {other:?}"),
    }
    match scenario(&bull, -1.0) {
        Scenario::Live {
            underlying,
            value,
            pnl_percent,
        } => {
            assert_abs_close(underlying, 22_128.341_4, 1e-10, "bull -1% u");
            assert_abs_close(value, 0.011_648_140_000_000_06, 1e-12, "bull -1% v");
            assert_abs_close(pnl_percent, -65.740_764_705_882_17, 1e-10, "bull -1% pnl");
        }
        other => panic!("expected live bull -1%, got {other:?}"),
    }
    match scenario(&bull, -2.0) {
        Scenario::Called {
            underlying,
            residual_max,
            pnl_percent_best,
        } => {
            assert_abs_close(underlying, 21_904.822_8, 1e-10, "bull -2% u");
            assert_abs_close(residual_max, 0.01, 1e-12, "bull -2% res");
            assert_abs_close(
                pnl_percent_best,
                -70.588_235_294_117_64,
                1e-10,
                "bull -2% pnl",
            );
        }
        other => panic!("expected called bull -2%, got {other:?}"),
    }
    match scenario(&bear, -1.0) {
        Scenario::Live {
            underlying,
            value,
            pnl_percent,
        } => {
            assert_abs_close(underlying, 22_128.341_4, 1e-10, "bear -1% u");
            assert_abs_close(value, 0.069_351_859_999_999_95, 1e-12, "bear -1% v");
            assert_abs_close(pnl_percent, 47.557_148_936_170_094, 1e-10, "bear -1% pnl");
        }
        other => panic!("expected live bear -1%, got {other:?}"),
    }
    match scenario(&bear, 3.0) {
        Scenario::Called {
            underlying,
            residual_max,
            pnl_percent_best,
        } => {
            assert_abs_close(underlying, 23_022.415_8, 1e-10, "bear +3% u");
            assert_abs_close(residual_max, 0.01, 1e-12, "bear +3% res");
            assert_abs_close(
                pnl_percent_best,
                -78.723_404_255_319_15,
                1e-10,
                "bear +3% pnl",
            );
        }
        other => panic!("expected called bear +3%, got {other:?}"),
    }
    match scenario(&call_w, 0.0) {
        Scenario::Live {
            underlying,
            value,
            pnl_percent,
        } => {
            assert_abs_close(underlying, 339.2, 1e-12, "call_w flat u");
            assert_abs_close(value, 0.0, 1e-12, "call_w flat v");
            assert_abs_close(pnl_percent, -100.0, 1e-12, "call_w flat pnl");
        }
        other => panic!("expected live call_w flat, got {other:?}"),
    }
    match scenario(&call_w, 30.0) {
        Scenario::Live {
            underlying,
            value,
            pnl_percent,
        } => {
            assert_abs_close(underlying, 440.96, 1e-10, "call_w +30% u");
            assert_abs_close(value, 0.164_799_999_999_999_9, 1e-12, "call_w +30% v");
            assert_abs_close(
                pnl_percent,
                184.137_931_034_482_56,
                1e-10,
                "call_w +30% pnl",
            );
        }
        other => panic!("expected live call_w +30%, got {other:?}"),
    }
    match scenario(&put_w, -20.0) {
        Scenario::Live {
            underlying,
            value,
            pnl_percent,
        } => {
            assert_abs_close(underlying, 271.36, 1e-10, "put_w -20% u");
            assert_abs_close(value, 0.286_399_999_999_999_9, 1e-12, "put_w -20% v");
            assert_abs_close(pnl_percent, 138.666_666_666_666_57, 1e-10, "put_w -20% pnl");
        }
        other => panic!("expected live put_w -20%, got {other:?}"),
    }

    assert_abs_close(points_per_percent(&bull).unwrap(), 3.4, 1e-12, "bull ppp");
    assert_abs_close(points_per_percent(&bear).unwrap(), 4.7, 1e-12, "bear ppp");
    assert_eq!(points_per_percent(&call_w), None);
    assert_eq!(points_per_percent(&put_w), None);

    assert_eq!(warrant_break_even(&bull), None);
    assert_eq!(warrant_break_even(&bear), None);
    assert_abs_close(
        warrant_break_even(&call_w).unwrap(),
        419.6,
        1e-12,
        "call_w be",
    );
    assert_abs_close(
        warrant_break_even(&put_w).unwrap(),
        288.0,
        1e-12,
        "put_w be",
    );

    assert_abs_close(
        implied_settlement_level(WarrantKind::BullCbbc, 22_108.0, 0.0001, 0.009_853).unwrap(),
        22_206.53,
        1e-10,
        "implied bull",
    );
    assert_abs_close(
        implied_settlement_level(WarrantKind::BearCbbc, 23_018.0, 0.0001, 0.0082).unwrap(),
        22_936.0,
        1e-10,
        "implied bear",
    );
    assert_eq!(
        implied_settlement_level(WarrantKind::BullCbbc, 22_228.0, 0.0001, 0.0),
        None
    );
    assert_eq!(
        implied_settlement_level(WarrantKind::BullCbbc, 22_228.0, 0.0001, -0.001),
        None
    );
    assert_eq!(
        implied_settlement_level(WarrantKind::BullCbbc, 22_228.0, 0.0, 0.005),
        None
    );
    assert_eq!(
        implied_settlement_level(WarrantKind::CallWarrant, 408.0, 0.005, 0.05),
        None
    );
}

#[test]
fn distance_buckets_and_median_match_aiphabee_ts_goldens() {
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[10.0, 2.0, 8.0]), Some(8.0));
    assert_eq!(median(&[10.0, 2.0, 8.0, 4.0]), Some(6.0));

    let points = [
        RiskPoint {
            bull: true,
            distance_percent: 0.0,
            gearing: 120.0,
            turnover: 50_000_000.0,
        },
        RiskPoint {
            bull: false,
            distance_percent: 0.75,
            gearing: 90.0,
            turnover: 30_000_000.0,
        },
        RiskPoint {
            bull: true,
            distance_percent: 1.0,
            gearing: 65.74,
            turnover: 417_000_000.0,
        },
        RiskPoint {
            bull: true,
            distance_percent: 1.8,
            gearing: 54.26,
            turnover: 83_000_000.0,
        },
        RiskPoint {
            bull: false,
            distance_percent: 2.0,
            gearing: 47.56,
            turnover: 200_000_000.0,
        },
        RiskPoint {
            bull: false,
            distance_percent: 4.99,
            gearing: 22.0,
            turnover: 100_000_000.0,
        },
        RiskPoint {
            bull: true,
            distance_percent: 10.0,
            gearing: 10.5,
            turnover: 80_000_000.0,
        },
        RiskPoint {
            bull: false,
            distance_percent: 15.2,
            gearing: 7.5,
            turnover: 40_000_000.0,
        },
    ];

    let buckets = distance_buckets(&points);
    assert_eq!(buckets.len(), 6);

    let expected = [
        DistanceBucket {
            label_from: 0.0,
            label_to: Some(1.0),
            bull_count: 1,
            bear_count: 1,
            bull_turnover: 50_000_000.0,
            bear_turnover: 30_000_000.0,
            median_gearing: Some(105.0),
            turnover_share_percent: Some(8.0),
        },
        DistanceBucket {
            label_from: 1.0,
            label_to: Some(2.0),
            bull_count: 2,
            bear_count: 0,
            bull_turnover: 500_000_000.0,
            bear_turnover: 0.0,
            median_gearing: Some(60.0),
            turnover_share_percent: Some(50.0),
        },
        DistanceBucket {
            label_from: 2.0,
            label_to: Some(3.0),
            bull_count: 0,
            bear_count: 1,
            bull_turnover: 0.0,
            bear_turnover: 200_000_000.0,
            median_gearing: Some(47.56),
            turnover_share_percent: Some(20.0),
        },
        DistanceBucket {
            label_from: 3.0,
            label_to: Some(5.0),
            bull_count: 0,
            bear_count: 1,
            bull_turnover: 0.0,
            bear_turnover: 100_000_000.0,
            median_gearing: Some(22.0),
            turnover_share_percent: Some(10.0),
        },
        DistanceBucket {
            label_from: 5.0,
            label_to: Some(10.0),
            bull_count: 0,
            bear_count: 0,
            bull_turnover: 0.0,
            bear_turnover: 0.0,
            median_gearing: None,
            turnover_share_percent: Some(0.0),
        },
        DistanceBucket {
            label_from: 10.0,
            label_to: None,
            bull_count: 1,
            bear_count: 1,
            bull_turnover: 80_000_000.0,
            bear_turnover: 40_000_000.0,
            median_gearing: Some(9.0),
            turnover_share_percent: Some(12.0),
        },
    ];

    for (i, (b, e)) in buckets.iter().zip(&expected).enumerate() {
        assert_eq!(b.label_from, e.label_from, "bucket {i} from");
        assert_eq!(b.label_to, e.label_to, "bucket {i} to");
        assert_eq!(b.bull_count, e.bull_count, "bucket {i} bull_count");
        assert_eq!(b.bear_count, e.bear_count, "bucket {i} bear_count");
        assert_abs_close(
            b.bull_turnover,
            e.bull_turnover,
            1e-6,
            &format!("bucket {i} bull_turnover"),
        );
        assert_abs_close(
            b.bear_turnover,
            e.bear_turnover,
            1e-6,
            &format!("bucket {i} bear_turnover"),
        );
        match (b.median_gearing, e.median_gearing) {
            (Some(a), Some(exp)) => assert_abs_close(a, exp, 1e-12, &format!("bucket {i} median")),
            (None, None) => {}
            other => panic!("bucket {i} median mismatch: {other:?}"),
        }
        assert_abs_close(
            b.turnover_share_percent.unwrap(),
            e.turnover_share_percent.unwrap(),
            1e-12,
            &format!("bucket {i} share"),
        );
    }

    // Zero total turnover -> turnover_share_percent is None for every bucket.
    let empty = distance_buckets(&[]);
    assert_eq!(empty.len(), 6);
    assert!(
        empty
            .iter()
            .all(|b| b.turnover_share_percent.is_none() && b.median_gearing.is_none())
    );
}
