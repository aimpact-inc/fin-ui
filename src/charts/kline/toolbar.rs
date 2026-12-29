//! The K-line workbench's toolbar: the period, and menus for the chart type and scale, the indicators, the drawing
//! tool and the rest. It holds no state of its own: the app keeps the settings and the tool, and the toolbar reports
//! each choice.

use nsh_base::{menu, menu_item, menu_separator};
use nsh_core::{AccessibilityRole, prelude::*};

use super::view::KLineSettings;
use super::{KLineChartType, KLineDrawingKind, KLineIndicatorSpec, KLinePriceScale, KLineStudy};
use crate::base::Locale;
use crate::charts::finance::cls;
use crate::core::kline::IndicatorName;
use crate::core::kline::view::{CHART_TYPES, PRICE_SCALES, Settings};

/// The props of [`KLineToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KLineToolbarProps {
    /// The bar periods the app offers, in order, such as `1m`, `5m`, `1D`; each shows as a button. None, no period
    /// buttons.
    #[prop(default)]
    pub periods: Prop<Vec<SharedString>>,
    /// The chart's settings, as the app keeps them: the period, chart type, price scale, volume pane, high and low
    /// labels and indicators the menus show checked.
    #[prop(default)]
    pub settings: Prop<KLineSettings>,
    /// The drawing tool on, the one `KLine`'s `drawingTool` has; none when the pointer pans.
    pub drawing_tool: Prop<Option<KLineDrawingKind>>,
    /// The chart counts the app lays out side by side, such as `[1, 2, 4]`: a menu offers them. None, no menu.
    #[prop(default)]
    pub layouts: Prop<Vec<u32>>,
    /// The chart count laid out now, one of `layouts`; the menu shows it checked.
    pub layout: Prop<Option<u32>>,
    /// Whether the workbench fills the window: the full-screen button shows it pressed and offers to leave.
    #[prop(default)]
    pub fullscreen: Prop<bool>,
    /// The language of the labels.
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// What the toolbar tells the app.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KLineToolbarEvent {
    /// The reader changed a setting (a period, the chart type, the scale, the volume pane, the high and low labels, an indicator) or reset
    /// them: the whole new settings, to keep and hand back as `settings`.
    #[args(settings)]
    SettingsChange(KLineSettings),
    /// The reader picked another period: load its bars. `onSettingsChange` carries it too.
    #[args(period)]
    PeriodChange(SharedString),
    /// The reader turned a drawing tool on, or off (`null`).
    #[args(tool)]
    DrawingToolChange(Option<KLineDrawingKind>),
    /// The reader asked to clear the drawings: remove every unlocked one, such as with `applyKLineDrawingCommand`'s
    /// `clear`.
    ClearDrawings,
    /// The reader asked for a picture of the chart: make one, such as with `renderKLineSvg` over the dates
    /// `KLine`'s `onRangeChange` last sent, and save or share it.
    Screenshot,
    /// The reader asked to fill the window (`true`) or to leave full screen: keep it and hand it back as
    /// `fullscreen`. The app lays the workbench out to fill its window, and on desktop can make the window full screen
    /// too.
    #[args(fullscreen)]
    FullscreenChange(bool),
    /// The reader picked how many charts to lay out, one of `layouts`: keep it and hand it back as `layout`. The app
    /// links the charts with `KLine`'s `linkedRange` and `linkedCrosshair`.
    #[args(charts)]
    LayoutChange(u32),
}

/// A chart count as the layout menu writes it.
fn layout_label(n: u32, l: Locale) -> SharedString {
    match (l, n) {
        (Locale::En, 1) => "1 chart".into(),
        (Locale::En, n) => format!("{n} charts").into(),
        (Locale::ZhHans, n) => format!("{n} 图").into(),
        (Locale::ZhHant | Locale::ZhHk, n) => format!("{n} 圖").into(),
    }
}

/// The labels, by locale: English, simplified and traditional Chinese.
fn tr(locale: Locale, en: &'static str, hans: &'static str, hant: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::ZhHans => hans,
        Locale::ZhHant | Locale::ZhHk => hant,
    }
}

fn chart_type_label(t: KLineChartType, l: Locale) -> &'static str {
    match t {
        KLineChartType::Candle => tr(l, "Candles", "蜡烛图", "蠟燭圖"),
        KLineChartType::HollowCandle => tr(l, "Hollow candles", "空心蜡烛", "空心蠟燭"),
        KLineChartType::Ohlc => tr(l, "OHLC bars", "美国线", "美國線"),
        KLineChartType::Line => tr(l, "Line", "折线", "折線"),
        KLineChartType::Area => tr(l, "Area", "面积图", "面積圖"),
        KLineChartType::HeikinAshi => tr(l, "Heikin-Ashi", "平均K线", "平均K線"),
    }
}

fn scale_label(s: KLinePriceScale, l: Locale) -> &'static str {
    match s {
        KLinePriceScale::Linear => tr(l, "Linear scale", "普通坐标", "普通座標"),
        KLinePriceScale::Log => tr(l, "Log scale", "对数坐标", "對數座標"),
        KLinePriceScale::Percent => tr(l, "Percent scale", "百分比坐标", "百分比座標"),
    }
}

fn tool_label(k: KLineDrawingKind, l: Locale) -> &'static str {
    use KLineDrawingKind as K;
    match k {
        K::TrendLine => tr(l, "Trend line", "趋势线", "趨勢線"),
        K::Ray => tr(l, "Ray", "射线", "射線"),
        K::ExtendedLine => tr(l, "Extended line", "直线", "直線"),
        K::HorizontalLine => tr(l, "Horizontal line", "水平线", "水平線"),
        K::HorizontalRay => tr(l, "Horizontal ray", "水平射线", "水平射線"),
        K::VerticalLine => tr(l, "Vertical line", "垂直线", "垂直線"),
        K::ParallelChannel => tr(l, "Parallel channel", "平行通道", "平行通道"),
        K::Rectangle => tr(l, "Rectangle", "矩形", "矩形"),
        K::FibRetracement => tr(l, "Fib retracement", "斐波那契回撤", "斐波那契回撤"),
        K::PriceRange => tr(l, "Price range", "价格区间", "價格區間"),
        K::RiskReward => tr(l, "Risk/reward", "盈亏比", "盈虧比"),
        K::Text => tr(l, "Note", "文字", "文字"),
    }
}

/// The drawing tools by group, as the menu lists them.
const TOOL_GROUPS: [(&str, &str, &str, &[KLineDrawingKind]); 4] = {
    use KLineDrawingKind as K;
    [
        (
            "Lines",
            "线",
            "線",
            &[
                K::TrendLine,
                K::Ray,
                K::ExtendedLine,
                K::HorizontalLine,
                K::HorizontalRay,
                K::VerticalLine,
            ],
        ),
        (
            "Shapes",
            "形状",
            "形狀",
            &[K::ParallelChannel, K::Rectangle],
        ),
        (
            "Measure",
            "测量",
            "測量",
            &[K::FibRetracement, K::PriceRange, K::RiskReward],
        ),
        ("Notes", "标注", "標註", &[K::Text]),
    ]
};

/// The indicators by pane, as the menu lists them.
const STUDY_GROUPS: [(&str, &str, &str, &[KLineStudy]); 3] = [
    (
        "Main chart",
        "主图",
        "主圖",
        &[
            KLineStudy::Ma,
            KLineStudy::Ema,
            KLineStudy::Sma,
            KLineStudy::Boll,
            KLineStudy::Bbi,
            KLineStudy::Sar,
            KLineStudy::Avp,
        ],
    ),
    (
        "Sub chart",
        "副图",
        "副圖",
        &[
            KLineStudy::Macd,
            KLineStudy::Rsi,
            KLineStudy::Kdj,
            KLineStudy::Bias,
            KLineStudy::Brar,
            KLineStudy::Cci,
            KLineStudy::Dmi,
            KLineStudy::Cr,
            KLineStudy::Psy,
            KLineStudy::Dma,
            KLineStudy::Trix,
            KLineStudy::Obv,
            KLineStudy::Vr,
            KLineStudy::Wr,
            KLineStudy::Mtm,
            KLineStudy::Emv,
            KLineStudy::Ao,
            KLineStudy::Roc,
            KLineStudy::Pvt,
        ],
    ),
    ("Volume", "成交量", "成交量", &[KLineStudy::Vol]),
];

const POPUP: &str =
    "min-w-44 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-md";
/// The indicator menu, wide enough for the sub chart's three columns.
const WIDE_POPUP: &str =
    "min-w-64 rounded-md border border-border bg-popover p-1 text-popover-foreground shadow-md";
const ITEM: &str =
    "flex-row items-center gap-2 rounded px-2 py-1.5 text-sm hover:bg-muted focus:bg-muted";
const HEADING: &str = "px-2 pt-2 pb-1 text-xs text-muted-foreground";
const SEPARATOR: &str = "my-1 h-px bg-border";
const TRIGGER: &str =
    "flex-row items-center gap-1 rounded-md px-2 py-1.5 text-sm text-foreground hover:bg-muted";

/// A section's title in a menu.
fn heading(text_of: impl Fn() -> &'static str + 'static) -> impl IntoElement {
    text(text_of).app_class(cls(HEADING))
}

/// A checkable item: `checked` says whether it shows a check, `radio` whether it is one choice of a group.
fn check_item(
    label: impl Fn() -> SharedString + Copy + 'static,
    checked: impl Fn() -> bool + Copy + 'static,
    radio: bool,
    choose: impl Fn() + 'static,
) -> impl IntoElement {
    menu_item()
        // Its name is the label alone; the check is its state, not part of its name.
        .accessibility_label(move || Some(label()))
        .checked(move || Some(checked()))
        .role(Some(if radio {
            AccessibilityRole::MenuItemRadio
        } else {
            AccessibilityRole::MenuItemCheckbox
        }))
        .app_class(cls(ITEM))
        .on_select(choose)
        .child(
            text(move || if checked() { "✓" } else { "" })
                .w(px(14.0))
                .app_class(cls("text-sm")),
        )
        .child(text(label))
}

/// A plain action.
fn action_item(
    label: impl Fn() -> &'static str + 'static,
    destructive: bool,
    choose: impl Fn() + 'static,
) -> impl IntoElement {
    menu_item()
        .destructive(destructive)
        .app_class(cls(
            "flex-row items-center rounded px-2 py-1.5 pl-7 text-sm hover:bg-muted focus:bg-muted data-destructive:text-destructive",
        ))
        .on_select(choose)
        .child(text(label))
}

/// A menu's trigger: its label and a caret.
fn trigger(
    label: impl Fn() -> SharedString + 'static,
    a11y: impl Fn() -> &'static str + 'static,
) -> View {
    view()
        .accessible(true)
        .label(move || SharedString::from(a11y()))
        .app_class(cls(TRIGGER))
        .child(text(label))
        .child(text("▾").app_class(cls("text-xs text-muted-foreground")))
}

/// The K-line workbench's toolbar: a button for each of the app's periods, and menus for the chart type and price
/// scale, the indicators, the drawing tool and more (clear the drawings, reset the chart). It keeps no state: the
/// app holds `settings` and `drawingTool`, hands them to `KLine` and back here, and changes them from the events.
/// The same changes are open to an agent through `applyKLineViewCommand`, `applyKLineCommand` and
/// `applyKLineDrawingCommand`.
#[component]
pub fn KLineToolbar(props: KLineToolbarProps, cx: Scope<KLineToolbarEvent>) -> impl IntoElement {
    let (settings, locale, tool, periods) = (
        props.settings,
        props.locale,
        props.drawing_tool,
        props.periods,
    );
    let change = move |f: &dyn Fn(&mut KLineSettings)| {
        let mut next = settings.get_untracked();
        f(&mut next);
        if next != settings.get_untracked() {
            cx.emit(KLineToolbarEvent::SettingsChange(next));
        }
    };
    let current_period = computed(move || {
        settings
            .get()
            .period
            .map(SharedString::from)
            .or_else(|| periods.with(|p| p.first().cloned()))
    });
    let studies = computed(move || {
        let s = settings.get();
        s.core()
            .studies
            .iter()
            .map(|s| s.name)
            .collect::<Vec<IndicatorName>>()
    });

    let period_buttons = dynamic(move || {
        periods
            .get()
            .into_iter()
            .map(|p| {
                let chosen = {
                    let p = p.clone();
                    move || current_period.get().as_ref() == Some(&p)
                };
                let pick = p.clone();
                let label = p.clone();
                nsh_base::button()
                    .accessibility_label(Some(p.clone()))
                    .selected(chosen.clone())
                    .app_class(move || {
                        cls(if chosen() {
                            "rounded-md bg-primary px-2 py-1.5 text-sm text-primary-foreground"
                        } else {
                            "rounded-md px-2 py-1.5 text-sm text-muted-foreground hover:bg-muted"
                        })
                    })
                    .on_press(move || {
                        if current_period.get_untracked().as_ref() == Some(&pick) {
                            return;
                        }
                        change(&|s| s.period = Some(pick.to_string()));
                        cx.emit(KLineToolbarEvent::PeriodChange(pick.clone()));
                    })
                    .child(text(label.clone()))
                    .into_element()
            })
            .collect::<Vec<AnyElement>>()
    });

    let chart_menu = menu()
        .popup_class(cls(POPUP))
        .trigger(trigger(
            move || chart_type_label(settings.get().chart_type, locale.get()).into(),
            move || tr(locale.get(), "Chart type", "图表类型", "圖表類型"),
        ))
        .child(heading(move || {
            tr(locale.get(), "Chart type", "图表类型", "圖表類型")
        }))
        .children(CHART_TYPES.map(|t| {
            let t = KLineChartType::of(t);
            check_item(
                move || chart_type_label(t, locale.get()).into(),
                move || settings.get().chart_type == t,
                true,
                move || change(&|s| s.chart_type = t),
            )
        }))
        .child(menu_separator().app_class(cls(SEPARATOR)))
        .child(heading(move || {
            tr(locale.get(), "Price scale", "价格坐标", "價格座標")
        }))
        .children(PRICE_SCALES.map(|s| {
            let s = KLinePriceScale::of(s);
            check_item(
                move || scale_label(s, locale.get()).into(),
                move || settings.get().price_scale == s,
                true,
                move || change(&|v| v.price_scale = s),
            )
        }))
        .child(menu_separator().app_class(cls(SEPARATOR)))
        .child(check_item(
            move || tr(locale.get(), "Volume", "成交量", "成交量").into(),
            move || settings.get().volume,
            false,
            move || change(&|s| s.volume = !s.volume),
        ))
        .child(check_item(
            move || tr(locale.get(), "High and low", "最高最低价", "最高最低價").into(),
            move || settings.get().extremes,
            false,
            move || change(&|s| s.extremes = !s.extremes),
        ));

    let indicator_menu = menu()
        .popup_class(cls(WIDE_POPUP))
        .trigger(trigger(
            move || tr(locale.get(), "Indicators", "指标", "指標").into(),
            move || tr(locale.get(), "Indicators", "指标", "指標"),
        ))
        .children(STUDY_GROUPS.map(|(en, hans, hant, list)| {
            // The sub chart's nineteen go three to a row, so the menu stays about as tall as the main chart's list.
            let items = view().app_class(cls(if list.len() > 8 {
                "grid grid-cols-3"
            } else {
                "flex flex-col"
            }));
            view()
                .child(heading(move || tr(locale.get(), en, hans, hant)))
                .child(items.children(list.iter().map(|&study| {
                    let name = study.name();
                    check_item(
                        move || name.as_str().into(),
                        move || studies.get().contains(&name),
                        false,
                        move || {
                            change(&|s| {
                                let mut list = s.core().studies;
                                if let Some(i) = list.iter().position(|x| x.name == name) {
                                    list.remove(i);
                                } else {
                                    list.push(crate::core::kline::command::Study::new(
                                        name,
                                        Vec::new(),
                                    ));
                                }
                                s.indicators = Some(
                                    list.iter()
                                        .map(|x| KLineIndicatorSpec {
                                            name: KLineStudy::of(x.name),
                                            params: (!x.params.is_empty())
                                                .then(|| x.params.clone()),
                                        })
                                        .collect(),
                                );
                            });
                        },
                    )
                })))
        }));

    let draw_menu = menu()
        .popup_class(cls(POPUP))
        .trigger(trigger(
            move || match tool.get() {
                Some(k) => tool_label(k, locale.get()).into(),
                None => tr(locale.get(), "Draw", "画线", "畫線").into(),
            },
            move || tr(locale.get(), "Drawing tool", "画线工具", "畫線工具"),
        ))
        .child(check_item(
            move || tr(locale.get(), "Off", "不画线", "不畫線").into(),
            move || tool.get().is_none(),
            true,
            move || {
                if tool.get_untracked().is_some() {
                    cx.emit(KLineToolbarEvent::DrawingToolChange(None));
                }
            },
        ))
        .children(TOOL_GROUPS.map(|(en, hans, hant, kinds)| {
            view()
                .child(heading(move || tr(locale.get(), en, hans, hant)))
                .children(kinds.iter().map(|&k| {
                    check_item(
                        move || tool_label(k, locale.get()).into(),
                        move || tool.get() == Some(k),
                        true,
                        move || {
                            if tool.get_untracked() != Some(k) {
                                cx.emit(KLineToolbarEvent::DrawingToolChange(Some(k)));
                            }
                        },
                    )
                }))
        }));

    let more_menu = menu()
        .popup_class(cls(POPUP))
        .align(Align::End)
        .trigger(trigger(
            move || tr(locale.get(), "More", "更多", "更多").into(),
            move || tr(locale.get(), "More", "更多", "更多"),
        ))
        .child(action_item(
            move || tr(locale.get(), "Screenshot", "截图", "截圖"),
            false,
            move || cx.emit(KLineToolbarEvent::Screenshot),
        ))
        .child(action_item(
            move || tr(locale.get(), "Clear drawings", "清除画线", "清除畫線"),
            true,
            move || cx.emit(KLineToolbarEvent::ClearDrawings),
        ))
        .child(action_item(
            move || tr(locale.get(), "Reset chart", "恢复默认", "恢復預設"),
            false,
            move || {
                change(&|s| {
                    *s = KLineSettings::of(&Settings {
                        period: s.period.clone(),
                        ..Settings::default()
                    });
                });
            },
        ));

    let (layouts, layout) = (props.layouts, props.layout);
    let layout_menu = dynamic(move || {
        let offered = layouts.get();
        (!offered.is_empty()).then(|| {
            menu()
                .popup_class(cls(POPUP))
                .trigger(trigger(
                    move || {
                        layout.get().map_or_else(
                            || tr(locale.get(), "Layout", "布局", "版面").into(),
                            |n| layout_label(n, locale.get()),
                        )
                    },
                    move || tr(locale.get(), "Layout", "布局", "版面"),
                ))
                .children(offered.into_iter().map(|n| {
                    check_item(
                        move || layout_label(n, locale.get()),
                        move || layout.get() == Some(n),
                        true,
                        move || {
                            if layout.get_untracked() != Some(n) {
                                cx.emit(KLineToolbarEvent::LayoutChange(n));
                            }
                        },
                    )
                }))
        })
    });
    let full = props.fullscreen;
    let fullscreen_label = move || {
        if full.get() {
            tr(locale.get(), "Exit full screen", "退出全屏", "退出全螢幕")
        } else {
            tr(locale.get(), "Full screen", "全屏", "全螢幕")
        }
    };
    let fullscreen_button = nsh_base::button()
        .accessibility_label(move || Some(SharedString::from(fullscreen_label())))
        .selected(move || full.get())
        .app_class(cls(TRIGGER))
        .on_press(move || cx.emit(KLineToolbarEvent::FullscreenChange(!full.get_untracked())))
        .child(text(move || SharedString::from(fullscreen_label())));

    scroll()
        .horizontal()
        .test_id("finance-kline-toolbar")
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(2.0))
                .app_class(cls("px-1 py-1"))
                .child(period_buttons)
                .child(
                    view()
                        .w(px(1.0))
                        .h(px(18.0))
                        .app_class(cls("mx-1 bg-border")),
                )
                .child(chart_menu)
                .child(indicator_menu)
                .child(draw_menu)
                .child(more_menu)
                .child(layout_menu)
                .child(fullscreen_button),
        )
}
