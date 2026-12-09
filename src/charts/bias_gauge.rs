//! `<BiasGauge snapshot={…} />`: the composite bias of fired signals ([`crate::core::signals::bias_score`]) on a
//! half circle from short (left, −100) to long (right, +100). The signed score is always written under the arc; the
//! arc's color, the convention's rise color for long and fall color for short, only repeats it. Give the gauge a
//! height with `class`.

use std::f32::consts::{FRAC_PI_2, PI};

use nsh_core::{SvgPaint, canvas::LineCap, prelude::*};

use crate::base::{Locale, PriceConvention, direction_class};
use crate::cards::data::{bias_text, snapshot_bias};
use crate::cards::labels::{labels, signals};
use crate::cards::spec::SignalSnapshot;
use crate::core::format::{Direction, NO_VALUE};

/// The arc's stroke width, in points.
const STROKE: f32 = 10.0;
/// The space under the arc's ends for the side labels, in points.
const LABEL_SPACE: f32 = 18.0;
/// The angle of the top of the arc (canvas angles run clockwise with y down).
const TOP: f32 = 3.0 * FRAC_PI_2;

/// The props of [`BiasGauge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BiasGaugeProps {
    /// The signals, as the app computed them; the same snapshot a [`crate::cards::signal_list::SignalList`] shows.
    pub snapshot: Prop<SignalSnapshot>,
    /// The language the score is written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes, and so the long side; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The arc's center and radius in a view of `size`; none when it has no room.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Arc {
    cx: f32,
    cy: f32,
    r: f32,
}

impl Arc {
    fn fit(size: Size<Points>) -> Option<Self> {
        let (w, h) = (size.width.0, size.height.0);
        let r = (w / 2.0).min(h - LABEL_SPACE) - STROKE / 2.0;
        (r > STROKE).then_some(Self {
            cx: w / 2.0,
            cy: r + STROKE / 2.0,
            r,
        })
    }

    /// The angle of `score` in `[-100, 100]`: π at −100, the top at 0, 2π at 100.
    fn angle(score: f64) -> f32 {
        TOP + (score / 100.0) as f32 * FRAC_PI_2
    }
}

fn layer(
    class: impl Fn() -> Option<SharedString> + 'static,
    draw: impl Fn(Painter) -> Painter + 'static,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(class)
        .child(
            canvas(move || {
                draw(
                    Painter::new()
                        .stroke_style_from_view(SvgPaint::CurrentColor)
                        .fill_style_from_view(SvgPaint::CurrentColor)
                        .line_width(px(STROKE))
                        .line_cap(LineCap::Round),
                )
            })
            .absolute()
            .inset_0(),
        )
}

/// The composite bias of the signals.
#[component]
pub fn BiasGauge(props: BiasGaugeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = signal(Size::<Points>::default());
    let arc = computed(move || Arc::fit(size.get()));
    let score = computed(move || props.snapshot.with(snapshot_bias));
    let tone = move || {
        let convention = PriceConvention::resolve(props.convention.get(), props.locale.get());
        let direction = match score.get() {
            Some(s) if s > 0.0 => Direction::Up,
            Some(s) if s < 0.0 => Direction::Down,
            _ => Direction::Flat,
        };
        Some(SharedString::from(direction_class(
            Some(direction),
            convention,
        )))
    };
    let text_of_score = computed(move || bias_text(score.get(), props.locale.get()));

    view()
        .relative()
        .overflow_hidden()
        .accessible(true)
        .label(move || {
            let locale = props.locale.get();
            let shown = text_of_score.get();
            let spoken = if shown == NO_VALUE {
                locale.no_value().to_owned()
            } else {
                shown
            };
            SharedString::from((labels(locale).labelled)(signals(locale).bias, &spoken))
        })
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        // The track, short to long.
        .child(layer(
            || Some("text-muted".into()),
            move |p| match arc.get() {
                Some(a) => p.begin_path().arc(a.cx, a.cy, a.r, PI, 2.0 * PI).stroke(),
                None => p,
            },
        ))
        // The score's arc, from the neutral top toward its side.
        .child(layer(tone, move |p| match (arc.get(), score.get()) {
            (Some(a), Some(s)) if s != 0.0 => {
                let end = Arc::angle(s);
                p.begin_path()
                    .arc(a.cx, a.cy, a.r, TOP.min(end), TOP.max(end))
                    .stroke()
            }
            _ => p,
        }))
        // The neutral mark at the top and the score's dot on the arc, in the plain foreground.
        .child(layer(
            || Some("text-foreground".into()),
            move |p| {
                let Some(a) = arc.get() else { return p };
                let p = p
                    .line_width(px(1.5))
                    .begin_path()
                    .move_to(px(a.cx), px(a.cy - a.r - STROKE / 2.0 - 3.0))
                    .line_to(px(a.cx), px(a.cy - a.r + STROKE / 2.0 + 3.0))
                    .stroke();
                match score.get() {
                    Some(s) => {
                        let at = Arc::angle(s);
                        p.begin_path()
                            .arc(
                                a.cx + a.r * at.cos(),
                                a.cy + a.r * at.sin(),
                                STROKE / 2.0 - 1.0,
                                0.0,
                                2.0 * PI,
                            )
                            .fill()
                    }
                    None => p,
                }
            },
        ))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let words = signals(locale);
            arc.get().map(|a| {
                let side =
                    |word: &'static str, left: f32| {
                        view()
                            .absolute()
                            .left(px(left))
                            .top(px(a.cy + STROKE / 2.0 + 2.0))
                            .w(px(2.0 * STROKE + 24.0))
                            .child(text(word).number_of_lines(1).app_class(Some(
                                "text-center text-xs text-muted-foreground".into(),
                            )))
                    };
                let label_width = 2.0 * STROKE + 24.0;
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .child(side(words.short, a.cx - a.r - label_width / 2.0))
                    .child(side(words.long, a.cx + a.r - label_width / 2.0))
                    .child(
                        view()
                            .absolute()
                            .left(px(0.0))
                            .right(px(0.0))
                            .top(px(a.cy - 36.0))
                            .items_center()
                            .child(text(text_of_score.get()).number_of_lines(1).app_class(Some(
                                "text-3xl font-semibold text-foreground tabular-nums".into(),
                            ))),
                    )
            })
        }))
}
