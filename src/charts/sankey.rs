//! `<Sankey nodes={…} links={…} />`: flows between stages, such as revenue into costs and profit. Ribbons are as thick
//! as their value. The layout is [`crate::core::layout::sankey_layout`]; this view paints it and labels each node with
//! its name and value, and with its share of the root flow when `show_percent` is on.
//!
//! Colors are the app's: a node is neutral or accent, and a ribbon takes its target's tone at low opacity. The tones
//! come from `neutral_class` (`text-muted-foreground` by default) and `accent_class` (`text-chart-1` by default, a data
//! color: an interactive color such as `primary` does not belong on a chart). Never red and green: a flow is not a rise
//! or a fall.

use nsh_core::{SvgPaint, element::CanvasArg, prelude::*};

use crate::base::Locale;
use crate::cards::spec::Unit;
use crate::core::format::{Figure, Measure, format_figure};
use crate::core::layout::sankey::sankey_root_shares;
use crate::core::layout::{self, Rect, SankeyConfig, SankeyLayout, SankeyLinkInput, sankey_layout};

/// The width reserved right of the last column for its labels, in points.
const LABEL_WIDTH: f32 = 132.0;
/// A node's width, in points.
const NODE_WIDTH: f64 = 10.0;
/// The least gap between two nodes in a column, in points.
const NODE_GAP: f64 = 18.0;
/// A label's line height (`text-xs`), in points.
const LABEL_LINE: f32 = 16.0;
/// The accent tone's color class when `accent_class` is not set.
const DEFAULT_ACCENT_CLASS: &str = "text-chart-1";
/// The neutral tone's color class when `neutral_class` is not set.
const DEFAULT_NEUTRAL_CLASS: &str = "text-muted-foreground";

/// How a node stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FlowTone {
    /// Gray: costs, the ordinary stages.
    #[default]
    Neutral,
    /// The app's accent: what the reader should follow, such as profit.
    Accent,
}

/// A stage.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SankeyNodeSpec {
    /// Unique among the nodes; links name it.
    pub id: SharedString,
    pub label: SharedString,
    /// Neutral by default.
    pub tone: Option<FlowTone>,
}

/// A flow from one stage to another.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SankeyLinkSpec {
    /// The `id` of the node it leaves.
    pub source: SharedString,
    /// The `id` of the node it enters.
    pub target: SharedString,
    /// How much flows, in the chart's unit; at least 0.
    pub value: f64,
}

/// The props of [`Sankey`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SankeyProps {
    /// The stages, in the order they first appear.
    #[prop(default)]
    pub nodes: Prop<Vec<SankeyNodeSpec>>,
    /// The flows: no cycles.
    #[prop(default)]
    pub links: Prop<Vec<SankeyLinkSpec>>,
    /// The scale of the values (one by default).
    #[prop(default)]
    pub unit: Prop<Unit>,
    /// The language the values are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// A caption above the chart naming the currency of the values, such as `CNY`; none by default.
    pub currency: Prop<Option<SharedString>>,
    /// Whether each node's label also shows its share of the root flow (default false). The roots are the nodes no
    /// link enters, and the share is of their combined value, so a single root reads 100%.
    #[prop(default)]
    pub show_percent: Prop<bool>,
    /// The color class of the accent nodes and their ribbons (`text-chart-1` by default).
    pub accent_class: Prop<Option<SharedString>>,
    /// The color class of the neutral nodes and their ribbons (`text-muted-foreground` by default).
    pub neutral_class: Prop<Option<SharedString>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The flows as the layout takes them: each link's node indices. A link naming an unknown node is dropped.
fn inputs(nodes: &[SankeyNodeSpec], links: &[SankeyLinkSpec]) -> Vec<SankeyLinkInput> {
    let at = |id: &SharedString| nodes.iter().position(|n| &n.id == id);
    links
        .iter()
        .filter_map(|l| {
            Some(SankeyLinkInput {
                source: at(&l.source)?,
                target: at(&l.target)?,
                value: l.value,
            })
        })
        .collect()
}

/// A positioned label.
#[derive(Clone, PartialEq)]
struct Label {
    x: f32,
    y: f32,
    name: SharedString,
    value: SharedString,
    /// The node's share of the root flow, when shown.
    share: Option<SharedString>,
}

fn tone_of(nodes: &[SankeyNodeSpec], index: usize) -> FlowTone {
    nodes.get(index).and_then(|n| n.tone).unwrap_or_default()
}

/// A tone's color class: the app's, or `default`.
fn tone_class(class: Prop<Option<SharedString>>, default: &'static str) -> SharedString {
    class.get().unwrap_or_else(|| default.into())
}

fn layer(
    class: impl Fn() -> SharedString + 'static,
    layout: Memo<Option<SankeyLayout>>,
    draw: impl Fn(Painter, &SankeyLayout) -> Painter + 'static,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(move || Some(class()))
        .child(
            canvas(move || {
                let p = Painter::new().fill_style_from_view(SvgPaint::CurrentColor);
                layout.with(|l| match l {
                    Some(l) => draw(p, l),
                    None => p,
                })
            })
            .absolute()
            .inset_0(),
        )
}

fn pt(p: layout::Point) -> Point<CanvasArg> {
    point(px(p.x as f32).into(), px(p.y as f32).into())
}

fn paint_links(p: Painter, l: &SankeyLayout, keep: impl Fn(usize) -> bool) -> Painter {
    l.links
        .iter()
        .filter(|link| keep(link.target))
        .fold(p, |p, link| {
            let (t, b) = (link.top, link.bottom);
            p.begin_path()
                .move_to(px(t.p0.x as f32), px(t.p0.y as f32))
                .bezier_curve_to(pt(t.p1), pt(t.p2), pt(t.p3))
                .line_to(px(b.p3.x as f32), px(b.p3.y as f32))
                .bezier_curve_to(pt(b.p2), pt(b.p1), pt(b.p0))
                .close_path()
                .fill()
        })
}

fn paint_nodes(p: Painter, l: &SankeyLayout, keep: impl Fn(usize) -> bool) -> Painter {
    l.nodes.iter().filter(|n| keep(n.index)).fold(p, |p, n| {
        let rect = Bounds::new(
            point(px(n.rect.x as f32), px(n.rect.y as f32)),
            Size {
                width: px(n.rect.width as f32),
                height: px(n.rect.height.max(1.0) as f32),
            },
        );
        p.begin_path().round_rect(rect, px(2.0)).fill()
    })
}

/// Flows between stages.
#[component]
pub fn Sankey(props: SankeyProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = signal(Size::<Points>::default());
    // The currency caption takes the top line; the diagram and its labels sit under it.
    let top = computed(move || {
        if props.currency.with(Option::is_some) {
            LABEL_LINE
        } else {
            0.0
        }
    });
    let layout = computed(move || {
        let s = size.get();
        let top = f64::from(top.get());
        let (w, h) = (
            f64::from(s.width.0 - LABEL_WIDTH),
            f64::from(s.height.0) - top,
        );
        if w <= NODE_WIDTH || h <= 0.0 {
            return None;
        }
        props.nodes.with(|nodes| {
            props.links.with(|links| {
                let config = SankeyConfig::new(Rect::new(0.0, top, w, h), NODE_WIDTH, NODE_GAP);
                sankey_layout(nodes.len(), &inputs(nodes, links), &config).ok()
            })
        })
    });
    let tones = computed(move || {
        props.nodes.with(|nodes| {
            (0..nodes.len())
                .map(|i| tone_of(nodes, i))
                .collect::<Vec<_>>()
        })
    });
    let accent = move |i: usize| tones.with(|t| t.get(i) == Some(&FlowTone::Accent));
    let accent_tone = move || tone_class(props.accent_class, DEFAULT_ACCENT_CLASS);
    let neutral = move || tone_class(props.neutral_class, DEFAULT_NEUTRAL_CLASS);
    let labels = computed(move || {
        let locale = props.locale.get().format();
        let measure = Measure::Amount(props.unit.get().into());
        let (height, top) = (size.get().height.0, top.get());
        let shares = if props.show_percent.get() {
            layout.with(|l| l.as_ref().map(sankey_root_shares))
        } else {
            None
        };
        layout.with(|l| {
            let Some(l) = l else { return Vec::new() };
            props.nodes.with(|nodes| {
                l.nodes
                    .iter()
                    .map(|n| Label {
                        x: (n.rect.x + n.rect.width) as f32 + 6.0,
                        // Centered on the node, and never past the chart's edges.
                        y: ((n.rect.y + n.rect.height / 2.0) as f32 - LABEL_LINE / 2.0)
                            .clamp(top, (height - LABEL_LINE).max(top)),
                        name: nodes
                            .get(n.index)
                            .map(|s| s.label.clone())
                            .unwrap_or_default(),
                        value: format_figure(Figure::new(measure, Some(n.value)), locale).into(),
                        share: shares
                            .as_ref()
                            .and_then(|s| s.get(n.index).copied())
                            .map(|p| {
                                format_figure(Figure::new(Measure::Percent, Some(p)), locale).into()
                            }),
                    })
                    .collect::<Vec<_>>()
            })
        })
    });

    view()
        .relative()
        .overflow_hidden()
        .accessible(true)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        .child(layer(
            move || format!("{} opacity-25", neutral()).into(),
            layout,
            move |p, l| paint_links(p, l, |i| !accent(i)),
        ))
        .child(layer(
            move || format!("{} opacity-30", accent_tone()).into(),
            layout,
            move |p, l| paint_links(p, l, accent),
        ))
        .child(layer(neutral, layout, move |p, l| {
            paint_nodes(p, l, |i| !accent(i))
        }))
        .child(layer(accent_tone, layout, move |p, l| {
            paint_nodes(p, l, accent)
        }))
        .child(dynamic(move || {
            props.currency.get().map(|currency| {
                view().absolute().left(px(0.0)).top(px(0.0)).child(
                    text(currency)
                        .number_of_lines(1)
                        .app_class(Some("text-xs text-muted-foreground".into())),
                )
            })
        }))
        .child(
            view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .child(dynamic(move || {
                    labels.with(|labels| {
                        labels
                            .iter()
                            .map(|l| {
                                view()
                                    .absolute()
                                    .left(px(l.x))
                                    .top(px(l.y))
                                    .flex_row()
                                    .gap_x(px(4.0))
                                    .child(text(l.name.clone()).number_of_lines(1).app_class(Some(
                                        "text-xs font-medium text-foreground".into(),
                                    )))
                                    .child(text(l.value.clone()).number_of_lines(1).app_class(
                                        Some("text-xs text-muted-foreground tabular-nums".into()),
                                    ))
                                    .children(l.share.clone().map(|share| {
                                        text(share).number_of_lines(1).app_class(Some(
                                            "text-xs text-muted-foreground tabular-nums".into(),
                                        ))
                                    }))
                            })
                            .collect::<Vec<_>>()
                    })
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &'static str) -> SankeyNodeSpec {
        SankeyNodeSpec {
            id: id.into(),
            label: id.into(),
            tone: None,
        }
    }

    #[test]
    fn links_name_nodes_by_id_and_unknown_ones_drop() {
        let nodes = [node("rev"), node("cost"), node("profit")];
        let links = [
            SankeyLinkSpec {
                source: "rev".into(),
                target: "cost".into(),
                value: 6.0,
            },
            SankeyLinkSpec {
                source: "rev".into(),
                target: "profit".into(),
                value: 4.0,
            },
            SankeyLinkSpec {
                source: "rev".into(),
                target: "tax".into(),
                value: 1.0,
            },
        ];
        let got = inputs(&nodes, &links);
        assert_eq!(got.len(), 2);
        assert_eq!((got[1].source, got[1].target, got[1].value), (0, 2, 4.0));
    }
}
