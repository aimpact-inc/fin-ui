//! `<QuoteHeader>`: a security's last price and move, its session, and its key figures.

use nsh_core::prelude::*;

use super::labels::research_labels;
use super::spec::QuoteSnapshot;
use crate::base::{Locale, PriceConvention, direction_class, range_track};
use crate::cards::common::{caption, classes, cls, delta_text};
use crate::cards::data::{currency_text, percent_text, price_text};
use crate::cards::portfolio::{direction, signed_percent};
use crate::core::format::{
    ChangeUnit, Figure, Measure, format_change, format_figure, format_percent_change_in,
};

/// The props of [`QuoteHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuoteHeaderProps {
    /// The quote, as the market-data tool returned it.
    pub snapshot: Prop<QuoteSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

fn stat(label: &'static str, value: String) -> View {
    view()
        .app_class(cls("min-w-32 flex-1 basis-0 flex-row items-baseline justify-between gap-2 border-b border-border py-1.5"))
        .child(text(label).app_class(cls("text-xs text-muted-foreground")))
        .child(text(value).number_of_lines(1).app_class(cls("text-sm tabular-nums text-foreground")))
}

/// The last price large in its move's color, the change in money and percent, the currency and session, an
/// after-hours price, then the session's figures and the 52-week range.
#[component]
pub fn QuoteHeader(props: QuoteHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = research_labels(locale);
        let l = locale.format();
        props.snapshot.with(|s| {
            let ink = direction_class(direction(s.change), convention);
            let change = s
                .change
                .map(|c| format_change(Measure::PerShare, Some(c), ChangeUnit::Abs, l).text);
            let mut session = s.currency.to_string();
            if let Some(word) = &s.session {
                session = format!("{session} · {word}");
            }
            let head = view()
                .app_class(cls("flex-row flex-wrap items-end gap-x-4 gap-y-2"))
                .child(text(price_text(Some(s.price), locale)).app_class(classes(format!("text-4xl font-semibold tabular-nums {ink}"))))
                .child(
                    view()
                        .app_class(cls("gap-0.5 pb-1"))
                        .child(
                            view()
                                .app_class(cls("flex-row gap-2"))
                                .children(change.map(|c| text(c).app_class(classes(format!("text-sm tabular-nums {ink}")))))
                                .children(s.change_percent.map(|p| {
                                    text(signed_percent(Some(p), locale)).app_class(classes(format!("text-sm tabular-nums {ink}")))
                                })),
                        )
                        .child(caption(session)),
                )
                .child(view().app_class(cls("flex-1")))
                .children(s.extended.as_ref().map(|e| {
                    view()
                        .app_class(cls("flex-row items-baseline gap-1.5 self-end rounded-md bg-muted px-2 py-1"))
                        .child(caption(format!("{} {}", e.label, price_text(Some(e.price), locale))))
                        .children(e.change_percent.map(|p| {
                            delta_text(&format_percent_change_in(Some(p), l), locale, convention, "text-xs")
                        }))
                }));
            let mut stats = Vec::new();
            let mut push = |label, value: Option<String>| {
                if let Some(v) = value {
                    stats.push(stat(label, v));
                }
            };
            push(w.open, s.open.map(|v| price_text(Some(v), locale)));
            push(w.high, s.high.map(|v| price_text(Some(v), locale)));
            push(w.low, s.low.map(|v| price_text(Some(v), locale)));
            push(w.previous_close, s.previous_close.map(|v| price_text(Some(v), locale)));
            push(w.turnover, s.turnover.map(|v| currency_text(Some(v), locale)));
            push(w.market_cap, s.market_cap.map(|v| currency_text(Some(v), locale)));
            push(w.pe, s.pe.map(|v| format_figure(Figure::new(Measure::Ratio, Some(v)), l)));
            push(w.dividend_yield, s.dividend_yield_percent.map(|v| percent_text(Some(v), locale)));
            let range = match (s.week52_low, s.week52_high) {
                (Some(low), Some(high)) => Some(range_track(
                    crate::base::range_position(low, high, s.price),
                    format!("{} {}", w.week52_low, price_text(Some(low), locale)),
                    format!("{} {}", w.week52_high, price_text(Some(high), locale)),
                )),
                _ => None,
            };
            view()
                .app_class(cls("gap-3"))
                .child(head)
                .child(view().app_class(cls("flex-row flex-wrap gap-x-6")).children(stats))
                .children(range)
        })
    })
}
