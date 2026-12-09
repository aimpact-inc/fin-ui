//! `<OptionGreeks>`: one contract's price and sensitivities, priced from its implied volatility, each with what it
//! means in a sentence.

use nsh_core::prelude::*;

use super::labels::option_labels;
use super::spec::{OptionContractSnapshot, OptionSide};
use super::{decimals, iv_text};
use crate::base::Locale;
use crate::cards::common::cls;
use crate::core::options::{Greeks, OptionKind, black_scholes};

/// The props of [`OptionGreeks`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OptionGreeksProps {
    /// The contract, as the data tool returned it.
    pub snapshot: Prop<OptionContractSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// The contract's Black-Scholes price and Greeks; `None` when its inputs cannot price it.
#[must_use]
pub fn contract_greeks(s: &OptionContractSnapshot) -> Option<Greeks> {
    let kind = match s.side {
        OptionSide::Call => OptionKind::Call,
        OptionSide::Put => OptionKind::Put,
    };
    black_scholes(
        kind,
        s.spot,
        s.strike,
        f64::from(s.days) / 365.0,
        s.iv_percent / 100.0,
        s.rate_percent / 100.0,
        s.dividend_yield_percent / 100.0,
    )
}

fn line(name: &'static str, value: String, says: String) -> View {
    view()
        .app_class(cls(
            "flex-row items-center gap-3 border-b border-border py-2",
        ))
        .child(text(name).app_class(cls("w-16 text-sm font-semibold text-foreground")))
        .child(text(value).number_of_lines(1).app_class(cls(
            "w-16 text-right text-base font-semibold tabular-nums text-foreground",
        )))
        .child(text(says).app_class(cls("flex-1 text-xs text-muted-foreground")))
}

/// The contract's price, then Delta, Gamma, Theta (a day's decay), Vega (a volatility point) and Rho (a rate point),
/// each with a sentence on what it means. Priced from the contract's implied volatility, so the figures agree with
/// each other.
#[component]
pub fn OptionGreeks(props: OptionGreeksProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = option_labels(locale);
        props.snapshot.with(|s| {
            let Some(g) = contract_greeks(s) else {
                return view().into_element();
            };
            let d = |v: f64, places: u8| decimals(Some(v), places, locale);
            let theta = if g.theta <= 0.0 {
                (w.theta_loses)(&d(-g.theta, 3))
            } else {
                (w.theta_gains)(&d(g.theta, 3))
            };
            view()
                .app_class(cls("gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-baseline gap-x-4 gap-y-1"))
                        .child(
                            text((w.option_price)(&decimals(Some(g.price), 2, locale))).app_class(
                                cls("text-sm font-semibold tabular-nums text-foreground"),
                            ),
                        )
                        .child(
                            text((w.iv_days)(&iv_text(Some(s.iv_percent), locale), s.days))
                                .app_class(cls("text-xs text-muted-foreground")),
                        ),
                )
                .child(
                    view()
                        .child(line("Delta", d(g.delta, 2), (w.delta_says)(&d(g.delta, 2))))
                        .child(line("Gamma", d(g.gamma, 3), (w.gamma_says)(&d(g.gamma, 3))))
                        .child(line("Theta", d(g.theta, 3), theta))
                        .child(line("Vega", d(g.vega, 3), (w.vega_says)(&d(g.vega, 3))))
                        .child(line("Rho", d(g.rho, 3), (w.rho_says)(&d(g.rho, 3)))),
                )
                .into_element()
        })
    })
}
