//! `<MarginSummary>`: a derivatives account's equity, unrealized PNL, maintenance margin and available balance over
//! its margin-usage bar.

use nsh_core::prelude::*;

use super::common::{caption, cls, delta_text, value_text};
use super::data::margin_summary_model;
use super::labels::derivatives;
use super::spec::MarginSummarySnapshot;
use crate::base::{Locale, PriceConvention, weight_bar};
use crate::core::layout::{MarginLevel, MarginThresholds};

/// The props of [`MarginSummary`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarginSummaryProps {
    /// The account, as the data tool returned it.
    pub snapshot: Prop<MarginSummarySnapshot>,
    /// Margin usage, in percent, from which the bar warns; 50 by default.
    pub warning_percent: Prop<Option<f64>>,
    /// Margin usage, in percent, from which the bar shows danger; 80 by default.
    pub danger_percent: Prop<Option<f64>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// A figure under its label.
fn tile(label: &'static str, value: impl IntoElement) -> View {
    view()
        .app_class(cls("min-w-32 flex-1 basis-0 gap-0.5"))
        .child(
            text(label)
                .number_of_lines(1)
                .app_class(cls("text-xs text-muted-foreground")),
        )
        .child(value)
}

const FIGURE: &str = "text-base font-semibold tabular-nums text-foreground";

/// The account's margin figures and how much of its margin is in use: the bar and its figure turn the warning
/// color, then the danger color, past the thresholds. Read-only: transfers stay in the host app.
#[component]
pub fn MarginSummary(props: MarginSummaryProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = derivatives(locale);
        let defaults = MarginThresholds::default();
        let thresholds = MarginThresholds {
            warning: props.warning_percent.get().unwrap_or(defaults.warning),
            danger: props.danger_percent.get().unwrap_or(defaults.danger),
        };
        props.snapshot.with(|s| {
            let model = margin_summary_model(s, thresholds, locale);
            let (fill, ink) = match model.level {
                MarginLevel::Normal => ("bg-chart-3", "text-foreground"),
                MarginLevel::Warning => ("bg-warning", "text-warning"),
                MarginLevel::Danger => ("bg-destructive", "text-destructive"),
            };
            view()
                .app_class(cls("gap-3"))
                .child(caption(s.settle_asset.clone()))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-x-4 gap-y-2"))
                        .child(tile(words.equity, value_text(model.equity, FIGURE, locale)))
                        .child(tile(
                            words.unrealized_pnl,
                            delta_text(
                                &model.unrealized_pnl,
                                locale,
                                convention,
                                "text-base font-semibold",
                            ),
                        ))
                        .child(tile(
                            words.maintenance_margin,
                            value_text(model.maintenance_margin, FIGURE, locale),
                        ))
                        .child(tile(
                            words.available_balance,
                            value_text(model.available_balance, FIGURE, locale),
                        )),
                )
                .child(
                    view()
                        .app_class(cls("flex-row items-center gap-3"))
                        .child(
                            text(words.margin_usage)
                                .number_of_lines(1)
                                .app_class(cls("text-xs text-muted-foreground")),
                        )
                        .child(weight_bar(s.margin_usage_percent, fill, "flex-1"))
                        .child(text(model.margin_usage).app_class(Some(SharedString::from(
                            format!("text-sm font-medium tabular-nums {ink}"),
                        )))),
                )
        })
    })
}
