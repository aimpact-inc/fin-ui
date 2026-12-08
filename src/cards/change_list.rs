//! `<ChangeListCard>`: movers with a sparkline of their path and their percent change.

use nsh_core::{SvgPaint, prelude::*};

use super::common::{cls, delta_text};
use super::spec::ChangeListSnapshot;
use crate::base::{Locale, PriceConvention};
use crate::core::format::format_percent_change_in;

/// The props of [`ChangeListCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChangeListCardProps {
    /// The movers, as the data tool returned them.
    pub snapshot: Prop<ChangeListSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// A small line of price levels in the first chart color; a flat series runs along the middle.
fn sparkline(values: Vec<f64>) -> impl IntoElement {
    let size = signal(Size::<Points>::default());
    view()
        .app_class(cls("absolute inset-0 text-chart-1"))
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        .child(
            canvas(move || {
                let s = size.get();
                let (w, h) = (s.width.0, s.height.0);
                let p = Painter::new()
                    .stroke_style_from_view(SvgPaint::CurrentColor)
                    .line_width(px(1.5));
                if values.len() < 2 || w <= 0.0 {
                    return p;
                }
                let low = values.iter().copied().fold(f64::INFINITY, f64::min);
                let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let span = high - low;
                let at = |i: usize| (i as f32 / (values.len() - 1) as f32) * w;
                let level = |v: f64| {
                    if span == 0.0 {
                        h / 2.0
                    } else {
                        h - 1.0 - ((v - low) / span) as f32 * (h - 2.0)
                    }
                };
                values
                    .iter()
                    .enumerate()
                    .fold(p.begin_path(), |p, (i, &v)| {
                        if i == 0 {
                            p.move_to(px(at(i)), px(level(v)))
                        } else {
                            p.line_to(px(at(i)), px(level(v)))
                        }
                    })
                    .stroke()
            })
            .absolute()
            .inset_0(),
        )
}

/// Movers by code and name, with their path and change.
#[component]
pub fn ChangeListCard(props: ChangeListCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        props.snapshot.with(|s| {
            view().app_class(cls("gap-2")).children(
                s.items
                    .iter()
                    .map(|entry| {
                        let change =
                            format_percent_change_in(entry.change_percent, locale.format());
                        view()
                            .app_class(cls("gap-0.5 border-b border-border pb-2"))
                            .child(
                                view()
                                    .app_class(cls("flex-row items-center gap-3"))
                                    .child(
                                        view()
                                            .app_class(cls("min-w-0 flex-1"))
                                            .child(text(entry.code.clone()).app_class(cls(
                                                "text-sm font-medium text-foreground",
                                            )))
                                            .child(
                                                text(entry.name.clone())
                                                    .number_of_lines(1)
                                                    .app_class(cls(
                                                        "text-xs text-muted-foreground",
                                                    )),
                                            ),
                                    )
                                    // The slot keeps its width without a sparkline, so the changes stay aligned.
                                    .child(
                                        view()
                                            .app_class(cls("relative h-6 w-20 shrink-0"))
                                            .children(
                                                (entry.series.len() > 1)
                                                    .then(|| sparkline(entry.series.clone())),
                                            ),
                                    )
                                    .child(delta_text(
                                        &change,
                                        locale,
                                        convention,
                                        "w-24 shrink-0 text-right text-sm",
                                    )),
                            )
                            .child(
                                text(entry.note.clone())
                                    .app_class(cls("text-xs text-muted-foreground")),
                            )
                    })
                    .collect::<Vec<_>>(),
            )
        })
    })
}
