//! How many CBBCs on an underlying were called each trading day of a month, as a weekday calendar shaded by count.

use nsh_core::prelude::*;

use super::labels::warrant_labels;
use super::spec::{CalledCalendarSnapshot, CalledMonth};
use crate::base::{Locale, segmented};
use crate::cards::common::{classes, cls};
use crate::cards::data::price_text;

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalledCalendarProps {
    /// The months, as the data tool returned them, oldest first.
    pub snapshot: Prop<CalledCalendarSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = i64::from((m + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Monday 0 … Sunday 6.
fn weekday(y: i64, m: u32, d: u32) -> u32 {
    // 1970-01-01 was a Thursday.
    (days_from_civil(y, m, d) + 3).rem_euclid(7) as u32
}

fn month_length(y: i64, m: u32) -> u32 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The month's weekdays as weeks of five slots, Monday first; `None` pads the first and last week.
fn weeks(month: &str) -> Vec<[Option<u32>; 5]> {
    let mut parts = month.split('-');
    let y: i64 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1970);
    let m: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1);
    let mut out: Vec<[Option<u32>; 5]> = Vec::new();
    let mut week = [None; 5];
    let mut any = false;
    for d in 1..=month_length(y, m) {
        let wd = weekday(y, m, d);
        if wd < 5 {
            week[wd as usize] = Some(d);
            any = true;
        }
        if wd == 4 && any {
            out.push(week);
            week = [None; 5];
            any = false;
        }
    }
    if any {
        out.push(week);
    }
    out
}

fn count_on(month: &CalledMonth, day: u32) -> Option<u32> {
    month
        .days
        .iter()
        .find(|d| d.date.get(8..10).and_then(|s| s.parse::<u32>().ok()) == Some(day))
        .map(|d| d.count)
}

/// A day's shade by its share of the month's busiest day.
fn shade(count: u32, most: u32) -> (&'static str, &'static str) {
    if count == 0 || most == 0 {
        return ("bg-muted", "text-muted-foreground");
    }
    let share = f64::from(count) / f64::from(most);
    if share > 0.75 {
        ("bg-primary", "text-primary-foreground")
    } else if share > 0.5 {
        ("bg-primary/60", "text-foreground")
    } else if share > 0.25 {
        ("bg-primary/35", "text-foreground")
    } else {
        ("bg-primary/15", "text-foreground")
    }
}

/// A month switch, the month's total and median implied settlement, and a Monday–Friday grid of days with the count
/// called on each, darker the more.
#[component]
pub fn CalledCalendar(props: CalledCalendarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    // The latest month first.
    let chosen = signal(props.snapshot.with(|s| s.months.len().saturating_sub(1)));
    let switch = dynamic(move || {
        let w = warrant_labels(props.locale.get());
        props.snapshot.with(|s| {
            (!s.months.is_empty()).then(|| {
                segmented(
                    s.months.iter().enumerate().map(|(i, m)| {
                        let (y, mo) = m.month.split_once('-').unwrap_or((&m.month, "1"));
                        (i, SharedString::from((w.month)(y, mo)))
                    }),
                    chosen,
                )
            })
        })
    });
    let calendar = dynamic(move || {
        let locale = props.locale.get();
        let w = warrant_labels(locale);
        props.snapshot.with(|s| {
            let Some(last) = s.months.len().checked_sub(1) else {
                return view().into_element();
            };
            let index = chosen.get().min(last);
            let month = &s.months[index];
            let most = month.days.iter().map(|d| d.count).max().unwrap_or(0);
            let total: u32 = month.days.iter().map(|d| d.count).sum();
            let mut summary = vec![(w.month_total)(total)];
            if let Some(m) = month.settlement_median {
                summary.push((w.month_settlement)(&price_text(Some(m.round()), locale)));
            }
            let head = view().app_class(cls("flex-row gap-1")).children(
                w.weekdays
                    .iter()
                    .map(|d| {
                        view()
                            .flex_grow(1.0)
                            .basis(px(0.0))
                            .app_class(cls("items-center"))
                            .child(text(*d).app_class(cls("text-xs text-muted-foreground")))
                    })
                    .collect::<Vec<_>>(),
            );
            let grid =
                weeks(&month.month).into_iter().map(|week| {
                    view().app_class(cls("flex-row gap-1")).children(
                        week.iter()
                            .map(|slot| {
                                // Every slot carries the same padding, so a padded day and an empty slot share a row evenly.
                                let cell = view()
                                    .flex_grow(1.0)
                                    .basis(px(0.0))
                                    .app_class(cls("h-11 px-1.5 py-1"));
                                match slot {
                                    None => cell,
                                    Some(day) => {
                                        let count = count_on(month, *day);
                                        let (bg, ink) = shade(count.unwrap_or(0), most);
                                        cell.app_class(classes(format!(
                                            "h-11 justify-between rounded-md px-1.5 py-1 {bg}"
                                        )))
                                        .child(text(day.to_string()).app_class(classes(format!(
                                            "text-xs tabular-nums opacity-80 {ink}"
                                        ))))
                                        .child(
                                            text(
                                                count
                                                    .filter(|c| *c > 0)
                                                    .map(|c| c.to_string())
                                                    .unwrap_or_default(),
                                            )
                                            .app_class(classes(format!(
                                                "self-end text-sm font-semibold tabular-nums {ink}"
                                            ))),
                                        )
                                    }
                                }
                            })
                            .collect::<Vec<_>>(),
                    )
                });
            view()
                .app_class(cls("gap-2"))
                .child(text(summary.join(" · ")).app_class(cls("text-xs text-muted-foreground")))
                .child(head)
                .children(grid.collect::<Vec<_>>())
                .into_element()
        })
    });
    view().app_class(cls("gap-2")).child(switch).child(calendar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekdays_fall_on_the_right_columns() {
        // 2026-10-01 is a Thursday.
        assert_eq!(weekday(2026, 10, 1), 3);
        let w = weeks("2026-10");
        assert_eq!(w[0], [None, None, None, Some(1), Some(2)]);
        assert_eq!(w[1], [Some(5), Some(6), Some(7), Some(8), Some(9)]);
        assert_eq!(
            w.last().copied(),
            Some([Some(26), Some(27), Some(28), Some(29), Some(30)])
        );
        assert_eq!(month_length(2028, 2), 29);
    }
}
