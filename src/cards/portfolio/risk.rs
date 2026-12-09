//! `<RiskPanel>`: a portfolio's risk figures, each with one plain sentence and a gauge.

use nsh_core::prelude::*;

use super::cents;
use super::labels::portfolio_labels;
use super::spec::RiskSnapshot;
use crate::base::{Locale, Tone, badge, weight_bar};
use crate::cards::common::{caption, cls};
use crate::cards::data::{percent_text, price_text};

/// The props of [`RiskPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RiskPanelProps {
    /// The figures, as the tool returned them.
    pub snapshot: Prop<RiskSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// The share of the largest three positions from which a portfolio reads as concentrated.
pub const CONCENTRATED: f64 = 40.0;

/// A figure's gauge: `value` as a percent of a scale where a common portfolio sits mid-way.
fn gauge(value: f64, full: f64) -> f64 {
    value.abs() / full * 100.0
}

fn metric(
    name: &str,
    figure: String,
    says: String,
    fill: f64,
    watch: Option<&'static str>,
) -> View {
    let warn = watch.is_some();
    view()
        .app_class(cls("gap-1 border-b border-border py-2.5"))
        .child(
            view()
                .app_class(cls("flex-row items-center gap-2"))
                .child(text(name.to_owned()).app_class(cls("text-sm font-medium text-foreground")))
                .children(watch.map(|w| badge(w, Tone::Warning)))
                .child(view().app_class(cls("flex-1")))
                .child(
                    text(figure)
                        .app_class(cls("text-sm font-semibold tabular-nums text-foreground")),
                ),
        )
        .child(
            view()
                .app_class(cls("flex-row items-center gap-3"))
                .child(text(says).app_class(cls("flex-1 text-xs text-muted-foreground")))
                .child(weight_bar(
                    fill,
                    if warn { "bg-warning" } else { "bg-chart-1" },
                    "w-24",
                )),
        )
}

/// Volatility, maximum drawdown, Sharpe ratio, market link and concentration, as far as the tool gave them: each
/// its figure, a sentence that says what it means, and a gauge; a concentrated portfolio is marked to watch.
#[component]
pub fn RiskPanel(props: RiskPanelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let w = portfolio_labels(locale);
        props.snapshot.with(|s| {
            let mut rows = Vec::new();
            if let Some(v) = s.volatility_percent {
                let p = percent_text(Some(v), locale);
                rows.push(metric(
                    w.volatility,
                    p.clone(),
                    (w.volatility_says)(&p),
                    gauge(v, 30.0),
                    None,
                ));
            }
            if let Some(d) = s.max_drawdown_percent {
                let mut says = (w.drawdown_says)(&percent_text(Some(d.abs()), locale));
                if let (Some(peak), Some(trough)) = (&s.drawdown_peak, &s.drawdown_trough) {
                    says.push_str(&(w.drawdown_dates)(peak, trough));
                }
                rows.push(metric(
                    w.max_drawdown,
                    percent_text(Some(-d.abs()), locale),
                    says,
                    gauge(d, 30.0),
                    None,
                ));
            }
            if let Some(x) = s.sharpe {
                let t = price_text(Some(x), locale);
                rows.push(metric(
                    w.sharpe,
                    t.clone(),
                    (w.sharpe_says)(&t),
                    gauge(x.max(0.0), 2.0),
                    None,
                ));
            }
            if let Some(b) = s.beta {
                rows.push(metric(
                    w.beta,
                    price_text(Some(b), locale),
                    (w.beta_says)(&percent_text(Some(cents(b)), locale)),
                    gauge(b, 1.5),
                    None,
                ));
            }
            if let Some(c) = s.top3_percent {
                let high = c >= CONCENTRATED;
                let p = percent_text(Some(c), locale);
                rows.push(metric(
                    w.concentration,
                    p.clone(),
                    (w.concentration_says)(&p, high),
                    gauge(c, 50.0),
                    high.then_some(w.watch),
                ));
            }
            view()
                .app_class(cls("gap-0"))
                .children(s.window.clone().map(caption))
                .children(rows)
        })
    })
}
