//! `<EconomicCalendar>`: data releases, rate decisions and speeches by day, each with its released, forecast and
//! previous figures.

use nsh_core::prelude::*;

use super::labels::{ResearchLabels, research_labels};
use super::spec::{EconomicCalendarSnapshot, EconomicEvent, EventImportance};
use crate::base::{Locale, segmented};
use crate::cards::common::{caption, cls, value_text};
use crate::core::format::{Comparison, Figure, format_difference, format_figure};
use crate::core::stats::Date;

/// The props of [`EconomicCalendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EconomicCalendarProps {
    /// The events, as the calendar tool returned them.
    pub snapshot: Prop<EconomicCalendarSnapshot>,
    /// The language of the chrome and the figures (English by default); events stay in the tool's words.
    #[prop(default)]
    pub locale: Prop<Locale>,
}

const HIGH_ONLY: usize = 1;

/// The events under their day, by time; a switch shows all or those of high importance.
///
/// A released figure is set against its forecast in plain ink: whether more is good depends on the figure and on what
/// the reader holds, so it takes no rise or fall color.
#[component]
pub fn EconomicCalendar(props: EconomicCalendarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let filter = signal(0usize);
    let switch = dynamic(move || {
        let w = research_labels(props.locale.get());
        segmented(
            [w.all.into(), w.high_importance.into()]
                .into_iter()
                .enumerate(),
            filter,
        )
    });
    let list = dynamic(move || {
        let locale = props.locale.get();
        let w = research_labels(locale);
        let least = if filter.get() == HIGH_ONLY {
            EventImportance::High
        } else {
            EventImportance::Low
        };
        props.snapshot.with(|s| {
            let days = by_day(&s.events, least);
            if days.is_empty() {
                return view().child(caption(w.no_events));
            }
            view().app_class(cls("gap-4")).children(
                days.into_iter()
                    .map(|(date, events)| {
                        view()
                            .child(
                                text(day_heading(date, w))
                                    .role(AccessibilityRole::Header)
                                    .app_class(cls(
                                        "pb-1 text-xs font-semibold tabular-nums text-foreground",
                                    )),
                            )
                            .children(
                                events
                                    .into_iter()
                                    .map(|e| event_row(e, locale))
                                    .collect::<Vec<_>>(),
                            )
                    })
                    .collect::<Vec<_>>(),
            )
        })
    });
    let zone = dynamic(move || {
        let w = research_labels(props.locale.get());
        props.snapshot.with(|s| caption((w.times_in)(&s.time_zone)))
    });
    view()
        .app_class(cls("gap-3"))
        .child(
            view()
                .app_class(cls("flex-row flex-wrap items-center gap-3"))
                .child(switch)
                .child(zone),
        )
        .child(list)
}

/// The events of `least` importance or more under their dates, both ascending; within a day, those without a time first.
fn by_day(
    events: &[EconomicEvent],
    least: EventImportance,
) -> Vec<(&SharedString, Vec<&EconomicEvent>)> {
    let mut shown: Vec<&EconomicEvent> = events.iter().filter(|e| e.importance >= least).collect();
    shown.sort_by_key(|e| (e.date.as_str(), e.time.as_deref()));
    let mut days: Vec<(&SharedString, Vec<&EconomicEvent>)> = Vec::new();
    for event in shown {
        match days.last_mut() {
            Some((date, day)) if **date == event.date => day.push(event),
            _ => days.push((&event.date, vec![event])),
        }
    }
    days
}

/// `2026-12-10 · Thu`; a date that is not one stays as written.
fn day_heading(date: &str, w: &ResearchLabels) -> String {
    Date::from_iso(date).map_or_else(
        |_| date.to_owned(),
        |d| {
            // 1970-01-01, day 0, was a Thursday.
            let weekday = (d.days_since_epoch() + 3).rem_euclid(7) as usize;
            format!("{date} · {}", w.weekdays[weekday])
        },
    )
}

fn event_row(event: &EconomicEvent, locale: Locale) -> View {
    let w = research_labels(locale);
    let measure = event.kind.measure(event.unit);
    let figures = [
        (
            w.actual,
            event.actual,
            "text-sm font-semibold text-foreground tabular-nums",
        ),
        (
            w.forecast,
            event.forecast,
            "text-sm text-foreground tabular-nums",
        ),
        (
            w.previous,
            event.previous,
            "text-sm text-foreground tabular-nums",
        ),
    ];
    let has_figures = figures.iter().any(|(_, value, _)| value.is_some());
    let surprise = (event.actual.is_some() && event.forecast.is_some()).then(|| {
        if event.actual == event.forecast {
            return w.as_forecast.to_owned();
        }
        let change = format_difference(
            Comparison {
                measure,
                current: event.actual,
                previous: event.forecast,
            },
            locale.format(),
        );
        (w.against_forecast)(&change.text)
    });
    let name = event.period.as_ref().map_or_else(
        || event.title.clone(),
        |period| format!("{} ({period})", event.title).into(),
    );
    view()
        .app_class(cls("flex-row gap-3 border-t border-border py-2.5"))
        .child(
            text(event.time.clone().unwrap_or_else(|| w.all_day.into())).app_class(cls(
                "w-12 pt-0.5 text-xs tabular-nums text-muted-foreground",
            )),
        )
        .child(
            view()
                .app_class(cls("flex-1 flex-row flex-wrap gap-x-4 gap-y-2"))
                .child(
                    view()
                        .app_class(cls("min-w-48 flex-1 basis-0 gap-1"))
                        .child(text(name).app_class(cls("text-sm text-foreground")))
                        .child(
                            view()
                                .app_class(cls("flex-row flex-wrap items-center gap-x-2 gap-y-1"))
                                .child(importance_mark(event.importance, w))
                                .child(caption(event.region.clone()))
                                .children(surprise.map(caption)),
                        ),
                )
                .children(has_figures.then(|| {
                    view()
                        .app_class(cls("min-w-48 flex-1 basis-0 flex-row gap-3"))
                        .children(
                            figures
                                .into_iter()
                                .map(|(label, value, class)| {
                                    let shown =
                                        format_figure(Figure::new(measure, value), locale.format());
                                    view()
                                        .app_class(cls("flex-1 basis-0 items-end gap-0.5"))
                                        .child(caption(label))
                                        .child(value_text(shown, class, locale))
                                })
                                .collect::<Vec<_>>(),
                        )
                })),
        )
}

/// Three dots, one filled for low importance and all of them for high.
fn importance_mark(importance: EventImportance, w: &ResearchLabels) -> View {
    let level = importance as usize;
    view()
        .accessible(true)
        .label(w.importance[level])
        .app_class(cls("flex-row items-center gap-0.5"))
        .children(
            (0..3)
                .map(|i| {
                    view().app_class(cls(if i <= level {
                        "size-1.5 rounded-full bg-foreground"
                    } else {
                        "size-1.5 rounded-full border border-muted-foreground"
                    }))
                })
                .collect::<Vec<_>>(),
        )
}
