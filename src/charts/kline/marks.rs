//! Reference marks on the price pane: the highest and lowest prices on screen, and the adjustment cutoff line.

use nsh_core::{SvgPaint, prelude::*};

use super::{
    Ctx, DASH, Frame, KLineSession, LEGEND_LINE, Label, Locale, TAG_PAD, WIDE_CHART, text_width,
};
use crate::core::kline::axis::Session;
use crate::core::kline::bars::Bar;
use crate::core::kline::drawing::format_price;
use crate::core::kline::{cutoff_bar, window_extremes};

/// The gap between a wick's tip and its price label, in points.
const TIP_GAP: f32 = 4.0;

/// One of the window's extremes, placed.
#[derive(Clone, PartialEq)]
pub(super) struct PlacedExtreme {
    /// The wick's tip.
    tip_x: f32,
    tip_y: f32,
    /// The price's level across the pane, drawn on a wide chart only.
    across: bool,
    label: Label,
}

/// The words of the extremes' labels and the cutoff's.
fn words(locale: Locale) -> [&'static str; 3] {
    match locale {
        Locale::En => ["High", "Low", "Adj. cutoff"],
        Locale::ZhHans => ["最高", "最低", "复权截点"],
        Locale::ZhHant | Locale::ZhHk => ["最高", "最低", "復權截點"],
    }
}

/// The highest high and the lowest low among the bars on screen, each labeled beside its wick's tip (right of it,
/// else left of it near the plot's right edge). On a wide chart a dashed level crosses the pane at each price too;
/// a narrow one keeps to the labels. Nothing when `on` is off, or for a price outside the pane.
pub(super) fn place_extremes(
    on: Prop<bool>,
    bars: Memo<Vec<Bar>>,
    frame: Memo<Frame>,
    ctx: Ctx,
    locale: Prop<Locale>,
) -> Memo<Vec<PlacedExtreme>> {
    computed(move || {
        if !on.get() {
            return Vec::new();
        }
        let plot = ctx.plot_width.get();
        let viewport = ctx.viewport.get();
        let [high, low, _] = words(locale.get());
        frame.with(|f| {
            let Some(e) = bars.with(|b| window_extremes(b, f.visible.clone())) else {
                return Vec::new();
            };
            let floor = f.main.rect.y + LEGEND_LINE * 2.0 + 4.0;
            [(e.high, high, true), (e.low, low, false)]
                .into_iter()
                .filter_map(|((index, price), word, top)| {
                    let y = f.main.scale.value_to_y(price);
                    if !(f.main.rect.y..=f.main.rect.bottom()).contains(&y) {
                        return None;
                    }
                    let x = viewport.index_to_x(index, plot);
                    let text: SharedString = format!("{word} {}", format_price(price)).into();
                    let width = text_width(&text) + TAG_PAD * 2.0;
                    let right = x + TIP_GAP;
                    let lx = if right + width <= plot {
                        right
                    } else {
                        (x - TIP_GAP - width).max(0.0)
                    };
                    let height = LEGEND_LINE + 2.0;
                    // Above the high and below the low, else level with the tip when that leaves the pane.
                    let ly = if top {
                        let above = y - TIP_GAP - height;
                        if above >= floor {
                            above
                        } else {
                            y - height / 2.0
                        }
                    } else {
                        let below = y + TIP_GAP;
                        if below + height <= f.main.rect.bottom() {
                            below
                        } else {
                            y - height / 2.0
                        }
                    };
                    Some(PlacedExtreme {
                        tip_x: x,
                        tip_y: y,
                        across: plot >= WIDE_CHART,
                        label: Label { x: lx, y: ly, text },
                    })
                })
                .collect()
        })
    })
}

/// The extremes' levels and leaders, in `class`'s stroke.
pub(super) fn extreme_layer<C>(
    class: C,
    placed: Memo<Vec<PlacedExtreme>>,
    frame: Memo<Frame>,
) -> impl IntoElement
where
    C: IntoReactive<Option<SharedString>> + 'static,
{
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(class)
        .child(
            canvas(move || {
                let p = Painter::new()
                    .stroke_style_from_view(SvgPaint::CurrentColor)
                    .line_width(px(1.0));
                frame.with(|f| {
                    let (left, right) = (f.main.rect.x, f.main.rect.right());
                    placed.with(|placed| {
                        placed.iter().fold(p, |p, m| {
                            let y = m.tip_y.round() + 0.5;
                            let p = if m.across {
                                p.line_dash(&DASH)
                                    .begin_path()
                                    .move_to(px(left), px(y))
                                    .line_to(px(right), px(y))
                                    .stroke()
                            } else {
                                p
                            };
                            // A short tick from the tip toward its label.
                            let toward = if m.label.x >= m.tip_x { 1.0 } else { -1.0 };
                            p.line_dash(&[])
                                .begin_path()
                                .move_to(px(m.tip_x), px(y))
                                .line_to(px(m.tip_x + toward * TIP_GAP), px(y))
                                .stroke()
                        })
                    })
                })
            })
            .absolute()
            .inset_0(),
        )
}

/// Where the adjustment cutoff falls: the x between the last adjusted bar and the first unadjusted one, with its
/// label's spot; nothing when that boundary is off screen.
#[derive(Clone, PartialEq)]
pub(super) struct PlacedCutoff {
    x: f32,
    label: Option<Label>,
}

/// The adjustment cutoff: a dashed vertical line across the price pane between the bar before `date` and the bar
/// on or after it, labeled at the pane's top left of the line when there is room.
pub(super) fn place_cutoff(
    date: Prop<Option<SharedString>>,
    session: Prop<KLineSession>,
    bars: Memo<Vec<Bar>>,
    frame: Memo<Frame>,
    ctx: Ctx,
    locale: Prop<Locale>,
) -> Memo<Option<PlacedCutoff>> {
    computed(move || {
        let date = date.get()?;
        let session = match session.get() {
            KLineSession::Trading => Session::TradingDay,
            KLineSession::Continuous => Session::Continuous,
        };
        let at = bars.with(|bars| {
            let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
            cutoff_bar(&dates, &date, session)
        })?;
        let plot = ctx.plot_width.get();
        let viewport = ctx.viewport.get();
        let x = (viewport.index_to_x(at - 1, plot) + viewport.index_to_x(at, plot)) / 2.0;
        if !(0.0..=plot).contains(&x) {
            return None;
        }
        let [.., word] = words(locale.get());
        let text: SharedString = word.into();
        let width = text_width(&text) + TAG_PAD * 2.0;
        let top = frame.with(|f| f.main.rect.y) + LEGEND_LINE * 2.0 + 4.0;
        let lx = x - 2.0 - width;
        let label = (lx >= 0.0).then_some(Label {
            x: lx,
            y: top,
            text,
        });
        Some(PlacedCutoff { x, label })
    })
}

/// The cutoff line, in `class`'s stroke, from the price pane's top to its bottom.
pub(super) fn cutoff_layer<C>(
    class: C,
    placed: Memo<Option<PlacedCutoff>>,
    frame: Memo<Frame>,
) -> impl IntoElement
where
    C: IntoReactive<Option<SharedString>> + 'static,
{
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(class)
        .child(
            canvas(move || {
                let p = Painter::new()
                    .stroke_style_from_view(SvgPaint::CurrentColor)
                    .line_width(px(1.0))
                    .line_dash(&DASH);
                let Some(c) = placed.get() else {
                    return p;
                };
                let x = c.x.round() + 0.5;
                frame.with(|f| {
                    p.begin_path()
                        .move_to(px(x), px(f.main.rect.y))
                        .line_to(px(x), px(f.main.rect.bottom()))
                        .stroke()
                })
            })
            .absolute()
            .inset_0(),
        )
}

/// The extremes' and the cutoff's labels, boxed in `tag_class` like the crosshair's tags, in `class`'s text color.
pub(super) fn mark_labels<C>(
    extremes: Memo<Vec<PlacedExtreme>>,
    cutoff: Memo<Option<PlacedCutoff>>,
    class: C,
    tag_class: Prop<Option<SharedString>>,
) -> impl IntoElement
where
    C: Fn() -> Option<SharedString> + Copy + 'static,
{
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            let mut labels: Vec<Label> =
                extremes.with(|e| e.iter().map(|m| m.label.clone()).collect());
            labels.extend(cutoff.get().and_then(|c| c.label));
            labels
                .into_iter()
                .map(|l| {
                    view()
                        .absolute()
                        .left(px(l.x))
                        .top(px(l.y))
                        .app_class(tag_class)
                        .child(text(l.text).text_xs().whitespace_nowrap().app_class(class))
                })
                .collect::<Vec<_>>()
        }))
}
