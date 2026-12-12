//! Touch controls live beside the chart so their presses never enter its gesture recognizer.

use nsh_base::{button, theme};
use nsh_core::{SvgPaint, prelude::*};

use super::{CorePoint, Ctx, Frame, Locale, Pin, Shared, WIDE_CHART, apply};
use crate::charts::finance::cls;
use crate::core::kline::{
    Action,
    gesture::KEY_ZOOM_FACTOR,
    viewport::{MAX_SPACING, MIN_SPACING},
};

const TARGET: f32 = 48.0;
const TOOLS: [Tool; 4] = [Tool::Crosshair, Tool::ZoomIn, Tool::ZoomOut, Tool::Reset];

#[derive(Clone, Copy, PartialEq)]
enum Dock {
    Hidden,
    Bottom,
    Side,
}

pub(super) fn with_tools(
    plot: View,
    input: Shared,
    ctx: Ctx,
    frame: Memo<Frame>,
    tools: Prop<Option<bool>>,
    locale: Prop<Locale>,
) -> View {
    let mobile = matches!(platform_name(), "ios" | "android");
    let bounds = signal(Size::<Points>::default());
    let dock = computed(move || {
        let size = bounds.get();
        let (w, h) = (size.width.0, size.height.0);
        let length = TARGET * TOOLS.len() as f32;
        if !tools.get().unwrap_or(mobile) {
            Dock::Hidden
        } else if w >= WIDE_CHART && w > h && h >= length {
            Dock::Side
        } else if w >= length && h >= 192.0 + TARGET + 1.0 {
            Dock::Bottom
        } else {
            Dock::Hidden
        }
    });
    view()
        .on_layout(move |b: &Bounds<Points>| bounds.set(b.size))
        .style_when(move || dock.get() == Dock::Side, |s| s.flex_row())
        .child(plot)
        .child(when(
            move || dock.get() != Dock::Hidden,
            move || {
                view()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .app_class(move || {
                        cls(if dock.get() == Dock::Side {
                            "flex-col border-l border-border"
                        } else {
                            "flex-row border-t border-border"
                        })
                    })
                    .children(TOOLS.map(|tool| tool.control(input.clone(), ctx, frame, locale)))
            },
        ))
}

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Crosshair,
    ZoomIn,
    ZoomOut,
    Reset,
}

impl Tool {
    fn label(self, locale: Locale) -> &'static str {
        let labels = match locale {
            Locale::En => ["Crosshair", "Zoom in", "Zoom out", "Reset chart"],
            Locale::ZhHans => ["十字线", "放大", "缩小", "重置图表"],
            Locale::ZhHant | Locale::ZhHk => ["十字線", "放大", "縮小", "重設圖表"],
        };
        labels[self as usize]
    }

    fn press(self, input: &Shared, ctx: Ctx, frame: Memo<Frame>) {
        input.borrow_mut().stop_fling();
        match self {
            Self::Crosshair => {
                ctx.crosshair.set(None);
                if ctx.pinned.get_untracked().is_some() {
                    ctx.pinned.set(None);
                    return;
                }
                let x = frame.with_untracked(|f| {
                    let index = f.visible.start + f.visible.len() / 2;
                    ctx.viewport
                        .get_untracked()
                        .index_to_x(index, f.main.rect.width)
                });
                ctx.pinned.set(Some(Pin { x, y: None }));
            }
            Self::ZoomIn | Self::ZoomOut => {
                let x = ctx
                    .pinned
                    .get_untracked()
                    .map_or_else(|| ctx.plot_width.get_untracked() / 2.0, |p| p.x);
                let at = CorePoint::new(x, 0.0);
                let factor = if self == Self::ZoomIn {
                    KEY_ZOOM_FACTOR
                } else {
                    KEY_ZOOM_FACTOR.recip()
                };
                apply(input, ctx, &[Action::Zoom { at, factor }]);
            }
            Self::Reset => ctx.reset(
                ctx.len.get_untracked(),
                frame.with_untracked(|f| f.size.width),
            ),
        }
    }

    fn control(
        self,
        input: Shared,
        ctx: Ctx,
        frame: Memo<Frame>,
        locale: Prop<Locale>,
    ) -> impl IntoElement {
        let selected = move || self == Self::Crosshair && ctx.pinned.get().is_some();
        let label = move || self.label(locale.get());
        button()
            .accessibility_label(move || Some(SharedString::from(label())))
            .tooltip(text(label).app_class(cls(
                "rounded bg-popover px-2 py-1 text-xs text-popover-foreground",
            )))
            .selected(selected)
            .disabled(move || {
                ctx.len.get() == 0
                    || match self {
                        Self::ZoomIn => ctx.viewport.get().spacing >= MAX_SPACING,
                        Self::ZoomOut => ctx.viewport.get().spacing <= MIN_SPACING,
                        _ => false,
                    }
            })
            .w(px(TARGET))
            .h(px(TARGET))
            .rounded_md()
            .items_center()
            .justify_center()
            .hover(|s| s.bg(move || theme().muted))
            .active(|s| s.bg(move || theme().accent))
            .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
            .disabled_style(|s| s.opacity(0.35))
            .on_press(move || self.press(&input, ctx, frame))
            .child(
                view()
                    .app_class(move || {
                        cls(if selected() {
                            "rounded-lg bg-primary stroke-primary-foreground p-2"
                        } else {
                            "rounded-lg stroke-foreground p-2"
                        })
                    })
                    .child(canvas(move || self.icon()).w(px(20.0)).h(px(20.0))),
            )
    }

    fn icon(self) -> Painter {
        let p = Painter::new()
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_width(px(1.75))
            .begin_path();
        match self {
            Self::ZoomIn | Self::ZoomOut => {
                let p = p.move_to(px(3.0), px(10.0)).line_to(px(17.0), px(10.0));
                if self == Self::ZoomIn {
                    p.move_to(px(10.0), px(3.0)).line_to(px(10.0), px(17.0))
                } else {
                    p
                }
            }
            Self::Crosshair => p
                .arc(px(10.0), px(10.0), px(6.5), 0.0, std::f32::consts::TAU)
                .move_to(px(10.0), px(0.5))
                .line_to(px(10.0), px(6.0))
                .move_to(px(10.0), px(14.0))
                .line_to(px(10.0), px(19.5))
                .move_to(px(0.5), px(10.0))
                .line_to(px(6.0), px(10.0))
                .move_to(px(14.0), px(10.0))
                .line_to(px(19.5), px(10.0)),
            Self::Reset => p
                .arc(px(10.0), px(10.0), px(7.0), -2.7, 2.7)
                .move_to(px(3.0), px(2.0))
                .line_to(px(3.0), px(7.0))
                .line_to(px(8.0), px(7.0)),
        }
        .stroke()
    }
}
