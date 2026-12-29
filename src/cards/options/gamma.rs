//! An option chain's gamma exposure by strike and expiry, computed from its open interest and implied volatilities.

use super::spec::{OptionChainSnapshot, OptionQuote};
use crate::core::options::{OpenContracts, OptionKind, gamma_exposure, gamma_flip};

/// What the chain does not say: the contract's size and the rates its options are priced with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GammaTerms {
    /// Units of the underlying in one contract.
    pub multiplier: f64,
    /// Risk-free rate in percent.
    pub rate_percent: f64,
    /// Dividend yield in percent.
    pub dividend_yield_percent: f64,
}

/// A chain's gamma exposure: the change in the open contracts' delta, in currency, when the underlying moves 1%.
#[derive(Debug, Clone, PartialEq)]
pub struct GammaBoard {
    /// Every strike of the chain, descending.
    pub strikes: Vec<f64>,
    /// `cells[strike][expiry]`, the call's exposure less the put's. `None` where the strike is not listed, or where a
    /// listed side lacks a figure its exposure needs.
    pub cells: Vec<Vec<Option<f64>>>,
    /// The sum of the cells; `None` when there is none.
    pub net: Option<f64>,
    /// The strike with the most call exposure across the expiries.
    pub call_wall: Option<f64>,
    /// The strike with the most put exposure across the expiries.
    pub put_wall: Option<f64>,
    /// The underlying's price at which the net exposure changes sign.
    pub flip: Option<f64>,
    /// Listed strike and expiry pairs left blank, and out of every figure, for lack of an implied volatility, an open
    /// interest or time to expiry.
    pub left_out: usize,
}

/// The gamma exposure of `chain` on `terms`.
#[must_use]
pub fn gamma_board(chain: &OptionChainSnapshot, terms: GammaTerms) -> GammaBoard {
    let (rate, dividend) = (
        terms.rate_percent / 100.0,
        terms.dividend_yield_percent / 100.0,
    );
    let mut strikes: Vec<f64> = chain
        .expiries
        .iter()
        .flat_map(|e| e.rows.iter().map(|r| r.strike))
        .collect();
    strikes.sort_by(|a, b| b.total_cmp(a));
    strikes.dedup();

    let mut book = Vec::new();
    let mut left_out = 0;
    // Each strike's call and put exposure over the expiries.
    let mut sides = vec![[0.0_f64; 2]; strikes.len()];
    let cells: Vec<Vec<Option<f64>>> = strikes
        .iter()
        .zip(&mut sides)
        .map(|(strike, side)| {
            chain
                .expiries
                .iter()
                .map(|expiry| {
                    let row = expiry.rows.iter().find(|r| r.strike == *strike)?;
                    let listed = [
                        (OptionKind::Call, row.call.as_ref()),
                        (OptionKind::Put, row.put.as_ref()),
                    ];
                    if listed.iter().all(|(_, quote)| quote.is_none()) {
                        return None;
                    }
                    let mut pair = [0.0; 2];
                    let mut contracts = Vec::with_capacity(2);
                    for ((kind, quote), out) in listed.into_iter().zip(&mut pair) {
                        let Some(quote) = quote else { continue };
                        let open = open_contracts(kind, quote, *strike, expiry.days, terms);
                        let exposure = open.and_then(|c| {
                            // No open contracts, no exposure, whatever the volatility.
                            if c.units == 0.0 {
                                return Some(0.0);
                            }
                            gamma_exposure(&c, chain.spot, rate, dividend)
                        });
                        let (Some(open), Some(exposure)) = (open, exposure) else {
                            left_out += 1;
                            return None;
                        };
                        *out = exposure;
                        contracts.push(open);
                    }
                    book.extend(contracts);
                    side[0] += pair[0];
                    side[1] += pair[1];
                    Some(pair[0] + pair[1])
                })
                .collect()
        })
        .collect();

    let known: Vec<f64> = cells.iter().flatten().filter_map(|v| *v).collect();
    let wall = |of: usize| {
        strikes
            .iter()
            .zip(&sides)
            .filter(|(_, side)| side[of] != 0.0)
            .max_by(|a, b| a.1[of].abs().total_cmp(&b.1[of].abs()))
            .map(|(strike, _)| *strike)
    };
    GammaBoard {
        net: (!known.is_empty()).then(|| known.iter().sum()),
        call_wall: wall(0),
        put_wall: wall(1),
        flip: gamma_flip(&book, chain.spot, rate, dividend),
        left_out,
        strikes,
        cells,
    }
}

fn open_contracts(
    kind: OptionKind,
    quote: &OptionQuote,
    strike: f64,
    days: u32,
    terms: GammaTerms,
) -> Option<OpenContracts> {
    let open_interest = quote.open_interest?;
    Some(OpenContracts {
        kind,
        strike,
        years: f64::from(days) / 365.0,
        vol: match quote.iv_percent {
            Some(iv) => iv / 100.0,
            None if open_interest == 0.0 => 0.0,
            None => return None,
        },
        units: open_interest * terms.multiplier,
    })
}

/// The `count` strikes nearest `spot`, as a range of `strikes` (descending).
#[must_use]
pub fn near_strikes(strikes: &[f64], spot: f64, count: usize) -> std::ops::Range<usize> {
    let away = |i: usize| (strikes[i] - spot).abs();
    let start = strikes.iter().take_while(|k| **k > spot).count();
    let mut near = start..start;
    while near.len() < count.min(strikes.len()) {
        if near.end == strikes.len() || (near.start > 0 && away(near.start - 1) <= away(near.end)) {
            near.start -= 1;
        } else {
            near.end += 1;
        }
    }
    near
}
