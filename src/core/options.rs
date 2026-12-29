//! European option pricing (Black-Scholes-Merton), max pain and multi-leg strategy math.
//!
//! Pure computation with no NSH dependency and no external math crate.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_2_SQRT_PI, PI};

/// Side of a European option contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
    /// Right to buy at the strike.
    Call,
    /// Right to sell at the strike.
    Put,
}

/// Black-Scholes-Merton theoretical price and Greeks.
///
/// Units:
/// - `price`: currency per unit of underlying
/// - `delta`: price change per unit move in spot (`∂V/∂S`)
/// - `gamma`: delta change per unit move in spot (`∂²V/∂S²`)
/// - `theta`: price change per calendar day (annual theta divided by `365`)
/// - `vega`: price change per 1 volatility point (`0.01` of annualized volatility)
/// - `rho`: price change per 1 interest-rate point (`0.01` of annualized rate)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Greeks {
    /// Theoretical option price per unit of underlying.
    pub price: f64,
    /// First derivative with respect to spot (`∂V/∂S`).
    pub delta: f64,
    /// Second derivative with respect to spot (`∂²V/∂S²`).
    pub gamma: f64,
    /// Time decay per calendar day (`(∂V/∂t) / 365`).
    pub theta: f64,
    /// Sensitivity per 1 volatility point (`0.01 * ∂V/∂σ`).
    pub vega: f64,
    /// Sensitivity per 1 interest-rate point (`0.01 * ∂V/∂r`).
    pub rho: f64,
}

/// Underlying or European option instrument for a multi-leg strategy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instrument {
    /// European option at `strike`.
    Option { kind: OptionKind, strike: f64 },
    /// The underlying asset itself.
    Underlying,
}

/// One leg of a multi-leg option/underlying strategy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    /// Option or underlying instrument.
    pub instrument: Instrument,
    /// Signed quantity: positive for long, negative for short (contracts or underlying units).
    pub quantity: f64,
    /// Entry price per unit (option premium paid/received, or entry price for the underlying).
    pub price: f64,
    /// Annualized implied volatility used by [`strategy_value_now`] for option legs.
    pub vol: Option<f64>,
}

/// Exact expiry P&L bounds and breakeven levels for a multi-leg strategy over `S >= 0`.
///
/// Conventions:
/// - `max_profit`: `None` when profit is unbounded as `S → ∞`; otherwise `Some(max_pnl)`.
///   If the strategy never profits, this is `Some(v)` with `v <= 0.0`.
/// - `max_loss`: `None` when loss is unbounded as `S → ∞`; otherwise `Some(-min_pnl)` —
///   a positive number giving the size of the loss (`Some(0.0)` when the worst case breaks even,
///   or `Some(v)` with `v < 0.0` when minimum expiry P&L is strictly positive).
/// - `breakevens`: ascending, deduplicated prices `S >= 0` where expiry P&L crosses or hits zero
///   on a non-flat linear segment.
#[derive(Clone, Debug, PartialEq)]
pub struct StrategySummary {
    /// Maximum expiry P&L, or `None` when unbounded as `S → ∞`.
    pub max_profit: Option<f64>,
    /// Maximum expiry loss (`-min_pnl`, positive for a loss), or `None` when unbounded as `S → ∞`.
    pub max_loss: Option<f64>,
    /// Ascending breakeven underlying prices in `[0, ∞)`.
    pub breakevens: Vec<f64>,
}

/// Black-Scholes-Merton price and Greeks with continuous dividend yield.
///
/// `years` is time to expiry in years, `vol` is annualized volatility (e.g. `0.25` for 25%),
/// `rate` is the continuously compounded risk-free rate, and `dividend_yield` is the continuous
/// dividend yield. Returns `None` if `spot`, `strike`, `years` or `vol` is not strictly positive,
/// or if any input is non-finite.
#[must_use]
pub fn black_scholes(
    kind: OptionKind,
    spot: f64,
    strike: f64,
    years: f64,
    vol: f64,
    rate: f64,
    dividend_yield: f64,
) -> Option<Greeks> {
    let inputs = [spot, strike, years, vol, rate, dividend_yield];
    if !inputs.iter().all(|v| v.is_finite())
        || spot <= 0.0
        || strike <= 0.0
        || years <= 0.0
        || vol <= 0.0
    {
        return None;
    }

    let sqrt_t = years.sqrt();
    let sigma_sqrt_t = vol * sqrt_t;

    let d1 = ((spot.ln() - strike.ln()) + (rate - dividend_yield + 0.5 * vol * vol) * years)
        / sigma_sqrt_t;
    let d2 = d1 - sigma_sqrt_t;
    let disc_q = (-dividend_yield * years).exp();
    let disc_r = (-rate * years).exp();
    let pdf_d1 = norm_pdf(d1);

    let gamma = disc_q * pdf_d1 / (spot * sigma_sqrt_t);
    let vega = spot * disc_q * pdf_d1 * sqrt_t / 100.0;
    let decay = -(spot * disc_q * pdf_d1 * vol) / (2.0 * sqrt_t);

    let (price, delta, annual_theta, rho) = match kind {
        OptionKind::Call => {
            let nd1 = norm_cdf(d1);
            let nd2 = norm_cdf(d2);
            (
                spot * disc_q * nd1 - strike * disc_r * nd2,
                disc_q * nd1,
                decay - rate * strike * disc_r * nd2 + dividend_yield * spot * disc_q * nd1,
                strike * years * disc_r * nd2 / 100.0,
            )
        }
        OptionKind::Put => {
            // Evaluate N(-d) directly instead of 1 - N(d) to avoid tail cancellation.
            let nmd1 = norm_cdf(-d1);
            let nmd2 = norm_cdf(-d2);
            (
                strike * disc_r * nmd2 - spot * disc_q * nmd1,
                -disc_q * nmd1,
                decay + rate * strike * disc_r * nmd2 - dividend_yield * spot * disc_q * nmd1,
                -strike * years * disc_r * nmd2 / 100.0,
            )
        }
    };

    Some(Greeks {
        price,
        delta,
        gamma,
        theta: annual_theta / 365.0,
        vega,
        rho,
    })
}

/// Strike (among `strikes`) minimizing total intrinsic value paid to option holders at expiry:
/// `sum_i (call_open_interest[i] * max(S - K_i, 0) + put_open_interest[i] * max(K_i - S, 0))`.
///
/// Returns `None` if `strikes` is empty or the slice lengths differ.
/// Ties are broken by picking the lowest strike.
#[must_use]
pub fn max_pain(
    strikes: &[f64],
    call_open_interest: &[f64],
    put_open_interest: &[f64],
) -> Option<f64> {
    if strikes.is_empty()
        || strikes.len() != call_open_interest.len()
        || strikes.len() != put_open_interest.len()
    {
        return None;
    }

    let mut best: Option<(f64, f64)> = None;
    for &s in strikes {
        let pain: f64 = strikes
            .iter()
            .zip(call_open_interest)
            .zip(put_open_interest)
            .map(|((&k, &call_oi), &put_oi)| call_oi * (s - k).max(0.0) + put_oi * (k - s).max(0.0))
            .sum();
        let better = match best {
            None => true,
            Some((best_s, best_pain)) => pain < best_pain || (pain == best_pain && s < best_s),
        };
        if better {
            best = Some((s, pain));
        }
    }
    best.map(|(s, _)| s)
}

/// The open contracts of one listed option, for its gamma exposure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenContracts {
    /// Call or put.
    pub kind: OptionKind,
    /// Its strike.
    pub strike: f64,
    /// Time to expiry in years.
    pub years: f64,
    /// Annualized implied volatility (`0.25` for 25%).
    pub vol: f64,
    /// Units of the underlying its open contracts cover: open interest times the contract's multiplier.
    pub units: f64,
}

/// The gamma exposure of `c` at `spot`: how much the delta of its open contracts, in currency, changes when the
/// underlying moves 1% (`gamma * units * spot^2 / 100`), a call's positive and a put's negative.
///
/// The signs are the usual assumption that dealers hold the calls and are short the puts; open interest does not say
/// who holds what. `rate` and `dividend_yield` are continuous. `None` where [`black_scholes`] has no gamma.
#[must_use]
pub fn gamma_exposure(c: &OpenContracts, spot: f64, rate: f64, dividend_yield: f64) -> Option<f64> {
    let greeks = black_scholes(c.kind, spot, c.strike, c.years, c.vol, rate, dividend_yield)?;
    let size = greeks.gamma * c.units * spot * spot / 100.0;
    size.is_finite().then_some(match c.kind {
        OptionKind::Call => size,
        OptionKind::Put => -size,
    })
}

/// How far from the spot [`gamma_flip`] looks, as a share of it, and in how many steps to each side.
const FLIP_REACH: f64 = 0.3;
const FLIP_STEPS: u32 = 120;

/// The underlying's price nearest `spot` at which the net [`gamma_exposure`] of `book` changes sign, each contract
/// keeping its volatility; `None` when it keeps one sign within 30% of the spot.
#[must_use]
pub fn gamma_flip(
    book: &[OpenContracts],
    spot: f64,
    rate: f64,
    dividend_yield: f64,
) -> Option<f64> {
    let net = |s: f64| -> f64 {
        book.iter()
            .filter_map(|c| gamma_exposure(c, s, rate, dividend_yield))
            .sum()
    };
    let step = spot * FLIP_REACH / f64::from(FLIP_STEPS);
    let at_spot = net(spot);
    if at_spot == 0.0 && net(spot - step) * net(spot + step) < 0.0 {
        return Some(spot);
    }
    // Walks away from the spot on both sides at once, so the first change of sign is the nearest.
    let mut edges = [(spot, at_spot); 2];
    for i in 1..=FLIP_STEPS {
        for (edge, side) in edges.iter_mut().zip([-1.0, 1.0]) {
            let next = spot + side * step * f64::from(i);
            let value = net(next);
            if value * edge.1 < 0.0 {
                let (mut near, mut far) = (edge.0, next);
                for _ in 0..40 {
                    let mid = f64::midpoint(near, far);
                    if net(mid) * edge.1 > 0.0 {
                        near = mid;
                    } else {
                        far = mid;
                    }
                }
                return Some(f64::midpoint(near, far));
            }
            *edge = (next, value);
        }
    }
    None
}

/// Strategy P&L at expiry for underlying price `spot`, including entry premiums/prices.
///
/// Option legs contribute `quantity * multiplier * (intrinsic(spot) - price)`.
/// Underlying legs contribute `quantity * multiplier * (spot - price)` — `multiplier` applies
/// to underlying legs as well (so `quantity: 1.0` with `multiplier: 100.0` represents 100 shares,
/// matching one equity option contract).
#[must_use]
pub fn payoff_at_expiry(legs: &[Leg], multiplier: f64, spot: f64) -> f64 {
    legs.iter()
        .map(|leg| {
            let terminal = match leg.instrument {
                Instrument::Option {
                    kind: OptionKind::Call,
                    strike,
                } => (spot - strike).max(0.0),
                Instrument::Option {
                    kind: OptionKind::Put,
                    strike,
                } => (strike - spot).max(0.0),
                Instrument::Underlying => spot,
            };
            leg.quantity * multiplier * (terminal - leg.price)
        })
        .sum()
}

/// Exact expiry summary (`max_profit`, `max_loss`, `breakevens`) from the piecewise-linear
/// payoff on `S >= 0`.
///
/// See [`StrategySummary`] for the sign and unboundedness conventions: `max_profit` is `Some(v)`
/// with `v <= 0.0` if the strategy never profits, and `max_loss` is `Some(-min_pnl)` (`Some(0.0)`
/// or negative if minimum expiry P&L is non-negative).
#[must_use]
pub fn strategy_summary(legs: &[Leg], multiplier: f64) -> StrategySummary {
    let pw = PiecewisePayoff::new(legs, multiplier);

    let mut max_payoff = pw.nodes[0].1;
    let mut min_payoff = pw.nodes[0].1;
    for &(_, y) in &pw.nodes[1..] {
        if y > max_payoff {
            max_payoff = y;
        }
        if y < min_payoff {
            min_payoff = y;
        }
    }

    let max_profit = if pw.tail_slope > 0.0 {
        None
    } else {
        Some(normalize_zero(max_payoff))
    };
    let max_loss = if pw.tail_slope < 0.0 {
        None
    } else {
        Some(normalize_zero(-min_payoff))
    };

    let mut breakevens = Vec::new();
    let push_root = |roots: &mut Vec<f64>, x: f64| {
        let x = normalize_zero(x);
        if let Some(&prev) = roots.last() {
            let tol = 1e-12 * (1.0 + prev.abs().max(x.abs()));
            if (x - prev).abs() <= tol {
                return;
            }
        }
        roots.push(x);
    };

    for pair in pw.nodes.windows(2) {
        let (x0, y0) = pair[0];
        let (x1, y1) = pair[1];
        if y0 == y1 {
            continue;
        }
        if (y0 <= 0.0 && y1 >= 0.0) || (y0 >= 0.0 && y1 <= 0.0) {
            let root = if y0 == 0.0 {
                x0
            } else if y1 == 0.0 {
                x1
            } else {
                x0 + (-y0 / (y1 - y0)) * (x1 - x0)
            };
            push_root(&mut breakevens, root);
        }
    }

    if let Some(&(last_x, last_y)) = pw.nodes.last()
        && pw.tail_slope != 0.0
        && ((pw.tail_slope > 0.0 && last_y <= 0.0) || (pw.tail_slope < 0.0 && last_y >= 0.0))
    {
        let root = if last_y == 0.0 {
            last_x
        } else {
            last_x - last_y / pw.tail_slope
        };
        push_root(&mut breakevens, root);
    }

    StrategySummary {
        max_profit,
        max_loss,
        breakevens,
    }
}

/// Strategy P&L if closed today at `spot` with `years` to expiry and risk-free `rate`.
///
/// Option legs are priced via [`black_scholes`] with `dividend_yield = 0.0` using each leg's
/// `vol`; underlying legs are valued at `spot` (with `multiplier` applied to every leg).
/// Returns `None` if an option leg has `vol: None` or [`black_scholes`] returns `None`.
#[must_use]
pub fn strategy_value_now(
    legs: &[Leg],
    multiplier: f64,
    spot: f64,
    years: f64,
    rate: f64,
) -> Option<f64> {
    let mut total = 0.0;
    for leg in legs {
        let current = match leg.instrument {
            Instrument::Option { kind, strike } => {
                let vol = leg.vol?;
                black_scholes(kind, spot, strike, years, vol, rate, 0.0)?.price
            }
            Instrument::Underlying => spot,
        };
        total += leg.quantity * multiplier * (current - leg.price);
    }
    Some(total)
}

/// Exact probability (in `0.0..=1.0`) that expiry P&L is strictly positive under a risk-neutral
/// lognormal terminal spot distribution `ln S_T ~ N(ln(spot) + (rate - vol^2 / 2) * years, vol^2 * years)`.
///
/// Integrates exact lognormal probability mass over the positive-payoff intervals of the
/// piecewise-linear expiry payoff. Returns `None` if `spot`, `years` or `vol` is not strictly
/// positive or is non-finite.
#[must_use]
pub fn probability_of_profit(
    legs: &[Leg],
    multiplier: f64,
    spot: f64,
    years: f64,
    vol: f64,
    rate: f64,
) -> Option<f64> {
    if ![spot, years, vol].iter().all(|v| v.is_finite() && *v > 0.0) {
        return None;
    }

    let sigma_sqrt_t = vol * years.sqrt();
    let mu = spot.ln() + (rate - 0.5 * vol * vol) * years;
    let pw = PiecewisePayoff::new(legs, multiplier);

    let mut prob = 0.0;
    for (lo, hi) in pw.positive_intervals() {
        let mass = match (lo > 0.0, hi) {
            (false, None) => 1.0,
            (false, Some(b)) => norm_cdf((b.ln() - mu) / sigma_sqrt_t),
            (true, None) => norm_cdf((mu - lo.ln()) / sigma_sqrt_t),
            (true, Some(b)) => {
                let za = (lo.ln() - mu) / sigma_sqrt_t;
                let zb = (b.ln() - mu) / sigma_sqrt_t;
                if za > 0.0 {
                    // Use upper-tail survival difference to avoid cancellation near 1.0.
                    norm_cdf(-za) - norm_cdf(-zb)
                } else {
                    norm_cdf(zb) - norm_cdf(za)
                }
            }
        };
        prob += mass;
    }
    Some(normalize_zero(prob.clamp(0.0, 1.0)))
}

struct PiecewisePayoff {
    nodes: Vec<(f64, f64)>,
    tail_slope: f64,
}

impl PiecewisePayoff {
    fn new(legs: &[Leg], multiplier: f64) -> Self {
        let mut xs = vec![0.0];
        for leg in legs {
            if let Instrument::Option { strike, .. } = leg.instrument {
                xs.push(strike);
            }
        }
        xs.sort_by(f64::total_cmp);
        xs.dedup();

        let nodes = xs
            .into_iter()
            .map(|x| (x, payoff_at_expiry(legs, multiplier, x)))
            .collect();

        // Above the highest strike every call and underlying leg has slope quantity * multiplier,
        // while every put expires worthless (slope 0).
        let mut raw_slope = 0.0;
        let mut slope_scale = 0.0;
        for leg in legs {
            let contributes = matches!(
                leg.instrument,
                Instrument::Underlying
                    | Instrument::Option {
                        kind: OptionKind::Call,
                        ..
                    }
            );
            if contributes {
                let s = leg.quantity * multiplier;
                raw_slope += s;
                slope_scale += s.abs();
            }
        }
        // Snap floating-point cancellation residue so balanced spreads stay bounded.
        let tail_slope = if raw_slope.abs() <= 1e-12 * slope_scale {
            0.0
        } else {
            raw_slope
        };

        Self { nodes, tail_slope }
    }

    fn positive_intervals(&self) -> Vec<(f64, Option<f64>)> {
        let mut intervals: Vec<(f64, Option<f64>)> = Vec::new();
        let mut push = |lo: f64, hi: Option<f64>| {
            if hi.is_some_and(|h| h <= lo) {
                return;
            }
            if let Some((_, prev_hi)) = intervals.last_mut()
                && *prev_hi == Some(lo)
            {
                *prev_hi = hi;
                return;
            }
            intervals.push((lo, hi));
        };

        for pair in self.nodes.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if y0 >= 0.0 && y1 >= 0.0 {
                if y0 > 0.0 || y1 > 0.0 {
                    push(x0, Some(x1));
                }
            } else if y0 < 0.0 && y1 > 0.0 {
                let root = x0 + (-y0 / (y1 - y0)) * (x1 - x0);
                push(root, Some(x1));
            } else if y0 > 0.0 && y1 < 0.0 {
                let root = x0 + (y0 / (y0 - y1)) * (x1 - x0);
                push(x0, Some(root));
            }
        }

        if let Some(&(last_x, last_y)) = self.nodes.last() {
            if self.tail_slope > 0.0 {
                let start = if last_y >= 0.0 {
                    last_x
                } else {
                    last_x - last_y / self.tail_slope
                };
                push(start, None);
            } else if self.tail_slope < 0.0 {
                if last_y > 0.0 {
                    let end = last_x - last_y / self.tail_slope;
                    push(last_x, Some(end));
                }
            } else if last_y > 0.0 {
                push(last_x, None);
            }
        }

        intervals
    }
}

fn normalize_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * PI).sqrt()
}

fn norm_cdf(x: f64) -> f64 {
    0.5 * erfc(-x * FRAC_1_SQRT_2)
}

/// Complementary error function accurate to ~1e-14 relative across the f64 domain:
/// positive-term Kummer series for `0 < x < 1.5` and modified Lentz evaluation of
/// Legendre's continued fraction for `x >= 1.5`.
fn erfc(x: f64) -> f64 {
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    if x == 0.0 {
        return 1.0;
    }
    if x > 27.5 {
        return 0.0;
    }

    let x2 = x * x;
    if x < 1.5 {
        let two_x2 = 2.0 * x2;
        let mut term = 1.0;
        let mut sum = 1.0;
        for k in 1..200_u32 {
            term *= two_x2 / f64::from(2 * k + 1);
            sum += term;
            if term <= sum * f64::EPSILON {
                break;
            }
        }
        let erf = FRAC_2_SQRT_PI * x * (-x2).exp() * sum;
        1.0 - erf
    } else {
        const TINY: f64 = 1e-300;
        let mut b = x2 + 0.5;
        let mut f = b;
        let mut c = b;
        let mut d = 0.0;
        for n in 1..500_u32 {
            let nf = f64::from(n);
            let a = -nf * (nf - 0.5);
            b += 2.0;
            d = b + a * d;
            if d.abs() < TINY {
                d = TINY;
            }
            c = b + a / c;
            if c.abs() < TINY {
                c = TINY;
            }
            d = 1.0 / d;
            let delta = c * d;
            f *= delta;
            if (delta - 1.0).abs() <= f64::EPSILON {
                break;
            }
        }
        (0.5 * FRAC_2_SQRT_PI * x * (-x2).exp()) / f
    }
}
