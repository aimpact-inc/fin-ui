//! `<PortfolioSummary>`: what a portfolio is worth, and what it made today, to date and per year.

use nsh_core::prelude::*;

use super::labels::portfolio_labels;
use super::spec::PortfolioSummarySnapshot;
use super::{signed_percent, tone};
use crate::base::{Locale, PriceConvention};
use crate::cards::common::{caption, classes, cls, delta_text};
use crate::core::format::{format_money, format_percent_change_in};

/// The props of [`PortfolioSummary`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PortfolioSummaryProps {
    /// The figures, as the portfolio tool returned them.
    pub snapshot: Prop<PortfolioSummarySnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a gain takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// A headline figure: its label, the figure, and the line under it.
fn tile(label: String, figure: String, figure_class: &'static str, under: Option<View>) -> View {
    view()
        .app_class(cls("min-w-36 flex-1 basis-0 gap-1"))
        .child(text(label).app_class(cls("text-xs text-muted-foreground")))
        .child(text(figure).number_of_lines(1).app_class(classes(format!(
            "text-xl font-semibold tabular-nums {figure_class}"
        ))))
        .children(under)
}

fn line(parts: Vec<AnyElement>) -> View {
    view()
        .app_class(cls("flex-row flex-wrap items-baseline gap-1"))
        .children(parts)
}

/// Total assets, today's gain or loss, the return to date and the annualized return, as far as the tool gave them.
#[component]
pub fn PortfolioSummary(props: PortfolioSummaryProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = portfolio_labels(locale);
        let l = locale.format();
        props.snapshot.with(|s| {
            let mut tiles = vec![tile(
                (words.total_assets)(&s.currency),
                format_money(Some(s.total_value), false, l),
                "text-foreground",
                s.cash.map(|c| {
                    line(vec![
                        caption((words.cash)(&format_money(Some(c), false, l))).into_element(),
                    ])
                }),
            )];
            if let Some(day) = s.day_change {
                let pct = format_percent_change_in(s.day_change_percent, l);
                tiles.push(tile(
                    words.today.into(),
                    format_money(Some(day), true, l),
                    tone(Some(day), convention),
                    s.day_change_percent.map(|_| {
                        line(vec![
                            delta_text(&pct, locale, convention, "text-xs").into_element(),
                        ])
                    }),
                ));
            }
            if let Some(total) = s.total_return {
                let pct = format_percent_change_in(s.total_return_percent, l);
                let mut under = Vec::new();
                if s.total_return_percent.is_some() {
                    under.push(delta_text(&pct, locale, convention, "text-xs").into_element());
                }
                if let Some(since) = &s.since {
                    under.push(caption((words.since)(since)).into_element());
                }
                tiles.push(tile(
                    words.total_return.into(),
                    format_money(Some(total), true, l),
                    tone(Some(total), convention),
                    (!under.is_empty()).then(|| line(under)),
                ));
            }
            if let Some(annual) = s.annualized_return_percent {
                tiles.push(tile(
                    words.annualized.into(),
                    signed_percent(Some(annual), locale),
                    tone(Some(annual), convention),
                    s.benchmark_annualized_percent.map(|b| {
                        line(vec![
                            caption((words.benchmark_same)(&signed_percent(Some(b), locale)))
                                .into_element(),
                        ])
                    }),
                ));
            }
            view()
                .app_class(cls("gap-3"))
                .children(
                    s.accounts
                        .filter(|n| *n > 1)
                        .map(|n| caption((words.accounts)(n))),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-x-6 gap-y-4"))
                        .children(tiles),
                )
        })
    })
}
