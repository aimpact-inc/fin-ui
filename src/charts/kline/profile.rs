//! The volume profile: how much traded at each price on screen, as bars from the price pane's right edge.

use nsh_core::{SvgPaint, prelude::*};

use super::{LEGEND_LINE, TAG_PAD, text_width};
use crate::core::kline::drawing::format_price;
use crate::core::kline::{Bar, Frame, VolumeProfile, volume_profile};

/// The longest bar's share of the price pane's width.
const REACH: f32 = 0.25;
/// The opacity of a row outside the value area, inside it, and of the point of control's.
const OUTSIDE: f32 = 0.15;
const INSIDE: f32 = 0.3;
const CONTROL: f32 = 0.6;

/// The profile of the bars on screen; none when `on` is off or they have no volume.
pub(super) fn visible_profile(
    on: Prop<bool>,
    bars: Memo<Vec<Bar>>,
    frame: Memo<Frame>,
) -> Memo<Option<VolumeProfile>> {
    let visible = computed(move || frame.with(|f| f.visible.clone()));
    computed(move || {
        if !on.get() {
            return None;
        }
        bars.with(|b| volume_profile(b, visible.get()))
    })
}

/// The point of control as the chart names it: `POC 43.55`.
pub(super) fn control_text(p: &VolumeProfile) -> String {
    format!("POC {}", format_price(p.control_price()))
}

/// The profile's bars behind the candles, in `class`'s fill.
pub(super) fn profile_layer(
    profile: Memo<Option<VolumeProfile>>,
    class: Prop<Option<SharedString>>,
    frame: Memo<Frame>,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(class)
        .child(
            canvas(move || {
                let p = Painter::new().fill_style_from_view(SvgPaint::CurrentColor);
                profile.with(|profile| {
                    let Some(profile) = profile else { return p };
                    frame.with(|f| {
                        let (pane, scale) = (f.main.rect, f.main.scale);
                        let most = profile.rows[profile.control].volume;
                        profile
                            .rows
                            .iter()
                            .enumerate()
                            .filter(|(_, row)| row.volume > 0.0)
                            .fold(p, |p, (i, row)| {
                                let top = scale.value_to_y(row.high);
                                let height = scale.value_to_y(row.low) - top;
                                let width = pane.width * REACH * (row.volume / most) as f32;
                                let alpha = if i == profile.control {
                                    CONTROL
                                } else if profile.value_area.contains(&i) {
                                    INSIDE
                                } else {
                                    OUTSIDE
                                };
                                // A gap of a point keeps the rows apart.
                                p.global_alpha(alpha).fill_rect(
                                    px(pane.right() - width),
                                    px(top + 0.5),
                                    px(width),
                                    px((height - 1.0).max(1.0)),
                                )
                            })
                    })
                })
            })
            .absolute()
            .inset_0(),
        )
}

/// The point of control's price at the end of its bar, boxed in `tag_class`, in `class`'s text color.
pub(super) fn profile_label(
    profile: Memo<Option<VolumeProfile>>,
    class: Prop<Option<SharedString>>,
    tag_class: Prop<Option<SharedString>>,
    frame: Memo<Frame>,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            profile.with(|profile| {
                let profile = profile.as_ref()?;
                let content = control_text(profile);
                let (x, y) = frame.with(|f| {
                    let pane = f.main.rect;
                    let width = text_width(&content) + TAG_PAD * 2.0;
                    let y = f.main.scale.value_to_y(profile.control_price()) - LEGEND_LINE / 2.0;
                    // Under the price pane's two-line legend and inside the pane.
                    let floor = pane.y + LEGEND_LINE * 2.0 + 4.0;
                    (
                        (pane.right() - pane.width * REACH - width - 2.0).max(0.0),
                        y.min(pane.bottom() - LEGEND_LINE).max(floor),
                    )
                });
                Some(
                    view()
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .app_class(tag_class)
                        .child(
                            text(content)
                                .text_xs()
                                .tabular_nums()
                                .whitespace_nowrap()
                                .app_class(class),
                        ),
                )
            })
        }))
}
