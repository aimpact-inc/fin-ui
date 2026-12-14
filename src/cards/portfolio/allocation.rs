//! `<Allocation>`: a donut of how a portfolio is split, and how far each part is from its target.

use nsh_base::plot::{SliceClass, pie, plot};
use nsh_core::{
    element::{RowAccessor, Rows},
    geometry::Radians,
    prelude::*,
};

use super::labels::portfolio_labels;
use super::spec::{AllocationGrouping, AllocationSnapshot};
use super::{Side, cents, figure, head, part, row};
use crate::base::{Locale, Tone, badge, segmented};
use crate::cards::common::{classes, cls};
use crate::cards::data::percent_text;

/// The props of [`Allocation`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AllocationProps {
    /// The splits, as the portfolio tool returned them.
    pub snapshot: Prop<AllocationSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// Where a part stands against its target: over or under by more than `tolerance` points, or on target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gap {
    Over(f64),
    Under(f64),
    OnTarget,
}

/// The gap of a part `percent` now with `target`.
#[must_use]
pub fn gap(percent: f64, target: f64, tolerance: f64) -> Gap {
    let off = cents(percent - target);
    if off > tolerance {
        Gap::Over(off)
    } else if -off > tolerance {
        Gap::Under(-off)
    } else {
        Gap::OnTarget
    }
}

fn split(g: &AllocationGrouping, tolerance: f64, locale: Locale) -> View {
    let words = portfolio_labels(locale);
    let n = g.slices.len();
    let rows = Rows::from_columns(
        n,
        [(
            SharedString::from("v"),
            g.slices.iter().map(|s| s.percent.max(0.0)).collect(),
        )],
    );
    let largest = g
        .slices
        .iter()
        .max_by(|a, b| a.percent.total_cmp(&b.percent));
    let donut = view()
        .app_class(cls("relative h-36 w-36 self-center"))
        .child(
            plot()
                .data(rows)
                .interactive(false)
                .accessibility_label(g.name.clone())
                .app_class(cls("h-36 w-36"))
                .child(
                    pie()
                        .value(RowAccessor::key("v"))
                        .inner_radius(relative(0.66))
                        .pad_angle(Radians(0.015))
                        .slice_class(SliceClass::from_fn(|i| {
                            SharedString::from(format!("fill-{}", part(i)))
                        })),
                ),
        )
        .children(largest.map(|s| {
            view()
                .app_class(cls("absolute inset-0 items-center justify-center"))
                .child(
                    text((words.share_of)(&s.label))
                        .app_class(cls("text-xs text-muted-foreground")),
                )
                .child(
                    text(percent_text(Some(s.percent), locale))
                        .app_class(cls("text-lg font-semibold tabular-nums text-foreground")),
                )
        }));
    let has_targets = g.slices.iter().any(|s| s.target_percent.is_some());
    let mut header = vec![
        (2.0, Side::Start, head(g.name.clone())),
        (1.0, Side::End, head(words.current)),
    ];
    if has_targets {
        header.push((1.0, Side::End, head(words.target)));
        header.push((1.4, Side::End, head(words.off_target)));
    }
    let lines = g.slices.iter().enumerate().map(|(i, s)| {
        let name = view()
            .app_class(cls("flex-row items-center gap-2"))
            .child(view().app_class(classes(format!("size-2.5 rounded-sm bg-{}", part(i)))))
            .child(
                text(s.label.clone())
                    .number_of_lines(1)
                    .app_class(cls("text-sm text-foreground")),
            );
        let mut cells = vec![
            (2.0, Side::Start, name.into_element()),
            (
                1.0,
                Side::End,
                figure(percent_text(Some(s.percent), locale), "text-foreground"),
            ),
        ];
        if has_targets {
            cells.push((
                1.0,
                Side::End,
                figure(
                    percent_text(s.target_percent, locale),
                    "text-muted-foreground",
                ),
            ));
            let standing = s.target_percent.map(|t| gap(s.percent, t, tolerance));
            cells.push((
                1.4,
                Side::End,
                match standing {
                    Some(Gap::Over(p)) => {
                        badge((words.over)(&percent_text(Some(p), locale)), Tone::Warning)
                            .into_element()
                    }
                    Some(Gap::Under(p)) => {
                        badge((words.under)(&percent_text(Some(p), locale)), Tone::Warning)
                            .into_element()
                    }
                    Some(Gap::OnTarget) => figure(words.on_target, "text-xs text-muted-foreground"),
                    None => figure("", ""),
                },
            ));
        }
        row(cells, false)
    });
    view().app_class(cls("gap-3")).child(donut).child(
        view()
            .child(row(header, true))
            .children(lines.collect::<Vec<_>>()),
    )
}

/// The current split as a donut (the largest part's share in its middle) over a table of each part's share now,
/// its target and how far off it is. Several splits get a switch.
#[component]
pub fn Allocation(props: AllocationProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(0usize);
    let switch = dynamic(move || {
        props.snapshot.with(|s| {
            (s.groupings.len() > 1).then(|| {
                segmented(
                    s.groupings.iter().map(|g| g.name.clone()).enumerate(),
                    selected,
                )
            })
        })
    });
    let shown = dynamic(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| {
            let tolerance = s.tolerance.unwrap_or(2.0);
            let at = selected.get().min(s.groupings.len().saturating_sub(1));
            s.groupings.get(at).map(|g| split(g, tolerance, locale))
        })
    });
    view().app_class(cls("gap-3")).child(switch).child(shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_on_target_within_the_tolerance() {
        assert_eq!(gap(52.0, 45.0, 2.0), Gap::Over(7.0));
        assert_eq!(gap(23.0, 30.0, 2.0), Gap::Under(7.0));
        assert_eq!(gap(13.5, 12.0, 2.0), Gap::OnTarget);
        assert_eq!(gap(0.3 + 0.1, 0.4, 0.0), Gap::OnTarget);
    }
}
