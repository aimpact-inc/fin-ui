//! `<Sankey nodes={…} links={…} />`: flows between stages, such as revenue into costs and profit. Ribbons are as thick
//! as their value. The layout is [`crate::core::layout::sankey_layout`]; this view paints it and labels each node with
//! its name and value.
//!
//! Colors are the app's: a node is neutral (`muted-foreground`) or accent (`primary`), and a ribbon takes its target's
//! tone at low opacity. Never red and green: a flow is not a rise or a fall.

use nsh_core::{SvgPaint, element::CanvasArg, prelude::*};

use crate::base::Locale;
use crate::cards::spec::Unit;
use crate::core::format::{Figure, Measure, format_figure};
use crate::core::layout::{self, Rect, SankeyConfig, SankeyLayout, SankeyLinkInput, sankey_layout};

/// The width reserved right of the last column for its labels, in points.
const LABEL_WIDTH: f32 = 132.0;
/// A node's width, in points.
const NODE_WIDTH: f64 = 10.0;
/// The least gap between two nodes in a column, in points.
const NODE_GAP: f64 = 18.0;
/// A label's line height (`text-xs`), in points.
const LABEL_LINE: f32 = 16.0;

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
}

fn tone_of(nodes: &[SankeyNodeSpec], index: usize) -> FlowTone {
    nodes.get(index).and_then(|n| n.tone).unwrap_or_default()
}

fn layer(
    class: &'static str,
    layout: Memo<Option<SankeyLayout>>,
    draw: impl Fn(Painter, &SankeyLayout) -> Painter + 'static,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(Some(SharedString::from(class)))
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
    let layout = computed(move || {
        let s = size.get();
        let (w, h) = (f64::from(s.width.0 - LABEL_WIDTH), f64::from(s.height.0));
        if w <= NODE_WIDTH || h <= 0.0 {
            return None;
        }
        props.nodes.with(|nodes| {
            props.links.with(|links| {
                let config = SankeyConfig::new(Rect::new(0.0, 0.0, w, h), NODE_WIDTH, NODE_GAP);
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
    let labels = computed(move || {
        let locale = props.locale.get().format();
        let measure = Measure::Amount(props.unit.get().into());
        let height = size.get().height.0;
        layout.with(|l| {
            let Some(l) = l else { return Vec::new() };
            props.nodes.with(|nodes| {
                l.nodes
                    .iter()
                    .map(|n| Label {
                        x: (n.rect.x + n.rect.width) as f32 + 6.0,
                        // Centered on the node, and never past the chart's edges.
                        y: ((n.rect.y + n.rect.height / 2.0) as f32 - LABEL_LINE / 2.0)
                            .clamp(0.0, (height - LABEL_LINE).max(0.0)),
                        name: nodes
                            .get(n.index)
                            .map(|s| s.label.clone())
                            .unwrap_or_default(),
                        value: format_figure(Figure::new(measure, Some(n.value)), locale).into(),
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
            "text-muted-foreground opacity-25",
            layout,
            move |p, l| paint_links(p, l, |i| !accent(i)),
        ))
        .child(layer("text-primary opacity-30", layout, move |p, l| {
            paint_links(p, l, accent)
        }))
        .child(layer("text-muted-foreground", layout, move |p, l| {
            paint_nodes(p, l, |i| !accent(i))
        }))
        .child(layer("text-primary", layout, move |p, l| {
            paint_nodes(p, l, accent)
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
