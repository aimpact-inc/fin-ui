//! `<Sankey nodes={…} links={…} />`: flows between stages, such as revenue into costs and profit. Ribbons are as thick
//! as their value. The layout is [`crate::core::layout::sankey_layout`]; this view paints it and labels each node with
//! its name and value, and with its share of the root flow when `show_percent` is on.
//!
//! A label sits on one line right of its node when every label fits before the next column. Where they do not, as on
//! a phone, each label is stacked above its node instead, and the gaps between nodes grow to hold it.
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
/// The space between a node and its label, in points.
const LABEL_SPACE: f32 = 6.0;
/// The space between a label's parts on one line, in points.
const PART_GAP: f32 = 4.0;
/// The fonts labels are measured in: a name is `text-xs font-medium`, a value or share `text-xs`. The app's font may
/// differ, so each width is padded by [`LABEL_SLACK`].
const NAME_FONT: &str = "500 12px sans-serif";
const VALUE_FONT: &str = "12px sans-serif";
const LABEL_SLACK: f32 = 4.0;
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

/// Where the labels go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Placement {
    /// On one line right of each node, where the columns are far enough apart.
    Beside,
    /// Above each node, in `lines` lines (name, then value and share on one line or two), with the gaps between
    /// nodes made tall enough to hold them: where the columns are too close for labels beside the nodes, as on a
    /// phone.
    Above { lines: u8 },
}

/// How a label lines up with its node when it sits above it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Align {
    Start,
    Center,
    End,
}

/// A node's label text and the widths it measures.
#[derive(Default)]
struct Texts {
    name: SharedString,
    value: SharedString,
    share: Option<SharedString>,
    name_width: f32,
    value_width: f32,
    share_width: f32,
}

impl Texts {
    /// Its width on one line.
    fn line(&self) -> f32 {
        self.name_width + PART_GAP + self.value_and_share()
    }

    /// The width of the value and share on one line.
    fn value_and_share(&self) -> f32 {
        if self.share.is_some() {
            self.value_width + PART_GAP + self.share_width
        } else {
            self.value_width
        }
    }

    /// Its width stacked in `lines` lines.
    fn stacked(&self, lines: u8) -> f32 {
        if lines >= 3 {
            self.name_width.max(self.value_width).max(self.share_width)
        } else {
            self.name_width.max(self.value_and_share())
        }
    }
}

/// A positioned label.
#[derive(Clone, PartialEq)]
struct Label {
    x: f32,
    y: f32,
    /// Its box's width when stacked above its node.
    width: f32,
    align: Align,
    name: SharedString,
    value: SharedString,
    /// The node's share of the root flow, when shown.
    share: Option<SharedString>,
}

/// The diagram and its labels, placed.
#[derive(Clone, PartialEq)]
struct Placed {
    layout: SankeyLayout,
    placement: Placement,
    labels: Vec<Label>,
}

/// The left edge of each column.
fn column_edges(l: &SankeyLayout) -> Vec<f32> {
    let mut edges = vec![f32::INFINITY; l.column_count];
    for n in &l.nodes {
        if let Some(edge) = edges.get_mut(n.column) {
            *edge = edge.min(n.rect.x as f32);
        }
    }
    edges
}

/// Whether every label fits on one line right of its node, before the next column. The last column's labels are
/// not checked: they always sit in the room kept right of it.
fn fits_beside(l: &SankeyLayout, texts: &[Texts]) -> bool {
    let edges = column_edges(l);
    l.nodes.iter().all(|n| {
        let (Some(t), Some(next)) = (texts.get(n.index), edges.get(n.column + 1)) else {
            return true;
        };
        let start = (n.rect.x + n.rect.width) as f32 + LABEL_SPACE;
        t.line() + LABEL_SLACK <= next - start - LABEL_SPACE
    })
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
    placed: Memo<Option<Placed>>,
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
                placed.with(|l| match l {
                    Some(l) => draw(p, &l.layout),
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
    let placed = computed(move || {
        let s = size.get();
        let top = top.get();
        let (width, height) = (s.width.0, s.height.0 - top);
        let locale = props.locale.get().format();
        let measure = Measure::Amount(props.unit.get().into());
        let show_percent = props.show_percent.get();
        props.nodes.with(|nodes| {
            props.links.with(|links| {
                let inputs = inputs(nodes, links);
                let lay = |x_width: f32, y: f32, y_height: f32, gap: f32| {
                    if f64::from(x_width) <= NODE_WIDTH || y_height <= 0.0 {
                        return None;
                    }
                    let bounds =
                        Rect::new(0.0, f64::from(y), f64::from(x_width), f64::from(y_height));
                    let config = SankeyConfig::new(bounds, NODE_WIDTH, f64::from(gap));
                    sankey_layout(nodes.len(), &inputs, &config).ok()
                };
                // The beside layout first: its node values give every label's text, whichever layout is kept.
                let beside = lay(width - LABEL_WIDTH, top, height, NODE_GAP as f32)
                    .or_else(|| lay(width, top, height, NODE_GAP as f32))?;
                let shares = show_percent.then(|| sankey_root_shares(&beside));
                let mut texts: Vec<Option<Texts>> = (0..nodes.len()).map(|_| None).collect();
                for n in &beside.nodes {
                    let name = nodes
                        .get(n.index)
                        .map(|s| s.label.clone())
                        .unwrap_or_default();
                    let value: SharedString =
                        format_figure(Figure::new(measure, Some(n.value)), locale).into();
                    let share: Option<SharedString> = shares
                        .as_ref()
                        .and_then(|s| s.get(n.index).copied())
                        .map(|p| {
                            format_figure(Figure::new(Measure::Percent, Some(p)), locale).into()
                        });
                    if let Some(slot) = texts.get_mut(n.index) {
                        *slot = Some(Texts {
                            name_width: measure_text(NAME_FONT, &name).0,
                            value_width: measure_text(VALUE_FONT, &value).0,
                            share_width: share
                                .as_ref()
                                .map_or(0.0, |s| measure_text(VALUE_FONT, s).0),
                            name,
                            value,
                            share,
                        });
                    }
                }
                let texts: Vec<Texts> = texts.into_iter().map(Option::unwrap_or_default).collect();
                if width - LABEL_WIDTH > NODE_WIDTH as f32 && fits_beside(&beside, &texts) {
                    let labels = beside
                        .nodes
                        .iter()
                        .filter_map(|n| {
                            let t = texts.get(n.index)?;
                            Some(Label {
                                x: (n.rect.x + n.rect.width) as f32 + LABEL_SPACE,
                                // Centered on the node, and never past the chart's edges.
                                y: ((n.rect.y + n.rect.height / 2.0) as f32 - LABEL_LINE / 2.0)
                                    .clamp(top, (top + height - LABEL_LINE).max(top)),
                                width: t.line() + LABEL_SLACK,
                                align: Align::Start,
                                name: t.name.clone(),
                                value: t.value.clone(),
                                share: t.share.clone(),
                            })
                        })
                        .collect();
                    return Some(Placed {
                        layout: beside,
                        placement: Placement::Beside,
                        labels,
                    });
                }

                // Above each node: two lines when the value and share fit side by side between columns, else three.
                #[allow(clippy::cast_precision_loss)]
                let pitch = if beside.column_count > 1 {
                    (width - NODE_WIDTH as f32) / (beside.column_count - 1) as f32
                } else {
                    width
                };
                let two = texts
                    .iter()
                    .all(|t| t.stacked(2) + LABEL_SLACK <= pitch - LABEL_SPACE);
                let lines: u8 = if two { 2 } else { 3 };
                let block = LABEL_LINE * f32::from(lines);
                let layout = lay(
                    width,
                    top + block + 2.0,
                    height - block - 2.0,
                    block + LABEL_SPACE,
                )?;
                let last = layout.column_count.saturating_sub(1);
                let labels = layout
                    .nodes
                    .iter()
                    .filter_map(|n| {
                        let t = texts.get(n.index)?;
                        let w = t.stacked(lines) + LABEL_SLACK;
                        let (left, align) = if n.column == 0 {
                            (n.rect.x as f32, Align::Start)
                        } else if n.column == last {
                            ((n.rect.x + n.rect.width) as f32 - w, Align::End)
                        } else {
                            (
                                (n.rect.x + n.rect.width / 2.0) as f32 - w / 2.0,
                                Align::Center,
                            )
                        };
                        Some(Label {
                            x: left.clamp(0.0, (width - w).max(0.0)),
                            y: n.rect.y as f32 - block - 2.0,
                            width: w,
                            align,
                            name: t.name.clone(),
                            value: t.value.clone(),
                            share: t.share.clone(),
                        })
                    })
                    .collect();
                Some(Placed {
                    layout,
                    placement: Placement::Above { lines },
                    labels,
                })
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
    view()
        .relative()
        .overflow_hidden()
        .accessible(true)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        .child(layer(
            move || format!("{} opacity-25", neutral()).into(),
            placed,
            move |p, l| paint_links(p, l, |i| !accent(i)),
        ))
        .child(layer(
            move || format!("{} opacity-30", accent_tone()).into(),
            placed,
            move |p, l| paint_links(p, l, accent),
        ))
        .child(layer(neutral, placed, move |p, l| {
            paint_nodes(p, l, |i| !accent(i))
        }))
        .child(layer(accent_tone, placed, move |p, l| {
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
                    placed.with(|placed| {
                        let Some(placed) = placed else {
                            return Vec::new();
                        };
                        placed
                            .labels
                            .iter()
                            .map(|l| label_view(l, placed.placement))
                            .collect::<Vec<_>>()
                    })
                })),
        )
}

/// One node's label: on one line, or stacked in a box that lines up with its node.
fn label_view(l: &Label, placement: Placement) -> View {
    let name = text(l.name.clone())
        .number_of_lines(1)
        .app_class(Some("text-xs font-medium text-foreground".into()));
    let figure = |s: SharedString| {
        text(s)
            .number_of_lines(1)
            .app_class(Some("text-xs text-muted-foreground tabular-nums".into()))
    };
    let at = view().absolute().left(px(l.x)).top(px(l.y));
    match placement {
        Placement::Beside => at
            .flex_row()
            .gap_x(px(PART_GAP))
            .child(name)
            .child(figure(l.value.clone()))
            .children(l.share.clone().map(figure)),
        Placement::Above { lines } => {
            let column = at.w(px(l.width)).app_class(Some(
                match l.align {
                    Align::Start => "items-start",
                    Align::Center => "items-center",
                    Align::End => "items-end",
                }
                .into(),
            ));
            if lines >= 3 {
                column
                    .child(name)
                    .child(figure(l.value.clone()))
                    .children(l.share.clone().map(figure))
            } else {
                column.child(name).child(
                    view()
                        .flex_row()
                        .gap_x(px(PART_GAP))
                        .child(figure(l.value.clone()))
                        .children(l.share.clone().map(figure)),
                )
            }
        }
    }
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
