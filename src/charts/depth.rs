//! `<DepthChart>`: an order book's cumulative bid and ask depth around the mid price, the spread at the center line,
//! the fill summary of the level under the pointer, and estimated liquidation bands when given.

use nsh_base::plot::{
    AreaY0, Curve, PlotAccessibilityValue, PlotText, PlotTextAlign, Scale, TickFormat, area, grid,
    line, plot, plot_axis, plot_label,
};
use nsh_core::{element::Rows, prelude::*};

use super::finance::{TICK, caption, cls, dash, key, owned, right_axis};
use crate::base::{Locale, PriceConvention, direction_class};
use crate::cards::data::{
    BookRowText, amount_text, book_depth, book_row_text, crypto_price_text, liquidation_bands,
    liquidation_size_text,
};
use crate::cards::labels::{DepthLabels, depth};
use crate::cards::spec::{LiquidationLevels, OrderBookSnapshot};
use crate::core::book::{Depth, Side, visible_bands};
use crate::core::format::{Direction, NO_VALUE};

/// The props of [`DepthChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DepthChartProps {
    /// The order book, as the data tool returned it.
    pub snapshot: Prop<OrderBookSnapshot>,
    /// Estimated liquidation levels drawn as bands behind the depth; none drawn without.
    pub liquidations: Prop<Option<LiquidationLevels>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default. Bids take a rise's, asks a fall's.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Headroom above the deeper side, for the spread's and the bands' labels.
const HEADROOM: f64 = 1.18;
/// The plot's side margins, for the axes' labels: `ml-8` and `mr-14`, in points.
const PLOT_MARGIN: f32 = 32.0 + 56.0;
/// The font the top labels are measured with: `text-xs`'s size.
const LABEL_FONT: &str = "12px sans-serif";

/// The labels kept along the plot's top edge, as spans in points from its left edge.
struct Fit {
    width: f32,
    x_lo: f64,
    x_hi: f64,
    kept: Vec<(f32, f32)>,
}

impl Fit {
    fn new(width: f32, x_lo: f64, x_hi: f64) -> Self {
        Self {
            width,
            x_lo,
            x_hi,
            kept: Vec::new(),
        }
    }

    /// Whether `label`, centered at price `x`, stays over the plot (its left margin and the axis labels' gap allowed)
    /// clear of the labels kept so far; it is kept when it does. Nothing fits before the plot has a width.
    fn keeps(&mut self, x: f64, label: &str) -> bool {
        let center = ((x - self.x_lo) / (self.x_hi - self.x_lo)) as f32 * self.width;
        // The text's width and a gap of 4 pt to each side (the spread label's `px-1`).
        let half = measure_text(LABEL_FONT, label).0 / 2.0 + 4.0;
        let (left, right) = (center - half, center + half);
        let clear = self.width > 0.0
            && left >= -28.0
            && right <= self.width + 8.0
            && self.kept.iter().all(|&(l, r)| right <= l || left >= r);
        if clear {
            self.kept.push((left, right));
        }
        clear
    }
}

/// The fill colors of a bid and an ask (`price-up`, `price-down`) under `convention`.
pub(crate) fn side_colors(convention: PriceConvention) -> (&'static str, &'static str) {
    let color = |d| direction_class(Some(d), convention).trim_start_matches("text-");
    (color(Direction::Up), color(Direction::Down))
}

/// The level a plot row is: every level in ascending price.
fn row_level(depth: &Depth, row: Option<u32>) -> Option<(Side, usize)> {
    let row = usize::try_from(row?).ok()?;
    depth
        .ascending()
        .get(row)
        .map(|&(side, index, _)| (side, index))
}

/// The cumulative depth of each side as filled step areas around the mid: quantities in the base asset up the right
/// axis, prices along the bottom. The pointer, or the arrow keys once the chart has the focus, picks a level and the
/// line under the chart sums filling the book through it; away from the chart that line shows the mid.
#[component]
pub fn DepthChart(props: DepthChartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let book = computed(move || props.snapshot.with(book_depth));
    let summary = computed(move || {
        let locale = props.locale.get();
        book.with(|book| {
            let book = book.as_ref().ok()?;
            let (side, index) = row_level(book, hovered.get())?;
            let summary = book.summary(side, index)?;
            Some(props.snapshot.with(|s| book_row_text(s, &summary, locale)))
        })
    });
    let width = signal(0.0_f32);
    view()
        .app_class(cls("gap-2"))
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let words = depth(locale);
            let (bid, ask) = side_colors(PriceConvention::resolve(props.convention.get(), locale));
            let banded = props
                .liquidations
                .with(|l| l.as_ref().is_some_and(|l| !l.levels.is_empty()));
            let base = props.snapshot.with(|s| s.pair.base.clone());
            legend(words, base, bid, ask, banded)
        }))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let words = depth(locale);
            let colors = side_colors(PriceConvention::resolve(props.convention.get(), locale));
            book.with(|book| match book {
                Ok(book) => props.snapshot.with(|s| {
                    props.liquidations.with(|bands| {
                        chart(
                            book,
                            s,
                            bands.as_ref(),
                            words,
                            colors,
                            locale,
                            props.accessibility_label.get(),
                            hovered,
                            summary,
                            width.get() - PLOT_MARGIN,
                        )
                    })
                }),
                Err(_) => caption(NO_VALUE).into_element(),
            })
        }))
        .child(dynamic(move || {
            let locale = props.locale.get();
            let words = depth(locale);
            let convention = PriceConvention::resolve(props.convention.get(), locale);
            summary.with(|row| match row {
                Some(row) => row_line(words, row, convention),
                None => {
                    let mid = book.with(|b| b.as_ref().ok().and_then(Depth::mid));
                    let digits = props.snapshot.with(|s| s.price_digits);
                    stat_line(words.mid, crypto_price_text(mid, digits, locale))
                }
            })
        }))
}

/// The swatches of the bids, the asks and, when drawn, the liquidation bands, after the base asset the quantities
/// count.
fn legend(
    words: &DepthLabels,
    base: SharedString,
    bid: &'static str,
    ask: &'static str,
    banded: bool,
) -> View {
    let swatch = |color: String, label: &'static str| {
        view()
            .app_class(cls("flex-row items-center gap-1"))
            .child(view().app_class(owned(format!("size-2.5 rounded-sm {color}"))))
            .child(text(label).app_class(cls("text-xs text-muted-foreground")))
    };
    view()
        .app_class(cls("flex-row flex-wrap items-center gap-x-3 gap-y-1"))
        .child(text(base).app_class(cls("text-xs text-muted-foreground")))
        .child(swatch(format!("bg-{bid}/40"), words.bid))
        .child(swatch(format!("bg-{ask}/40"), words.ask))
        .children(banded.then(|| swatch("bg-warning/30".to_owned(), words.liquidation)))
}

pub(crate) fn stat(label: &'static str, value: String, value_class: String) -> View {
    view()
        .app_class(cls("flex-row items-baseline gap-1"))
        .child(text(label).app_class(cls("text-xs text-muted-foreground")))
        .child(text(value).app_class(owned(format!("text-xs tabular-nums {value_class}"))))
}

pub(crate) fn stat_line(label: &'static str, value: String) -> AnyElement {
    view()
        .app_class(cls(
            "min-h-4 flex-row flex-wrap items-baseline gap-x-3 gap-y-1",
        ))
        .child(stat(label, value, "text-foreground".to_owned()))
        .into_element()
}

/// Filling the book through the level under the pointer: its side and price, its distance from the mid, the
/// average fill price and the size and value through it.
pub(crate) fn row_line(
    words: &DepthLabels,
    row: &BookRowText,
    convention: PriceConvention,
) -> AnyElement {
    let direction = if row.side == words.bid {
        Direction::Up
    } else {
        Direction::Down
    };
    let fg = || "text-foreground".to_owned();
    view()
        .app_class(cls(
            "min-h-4 flex-row flex-wrap items-baseline gap-x-3 gap-y-1",
        ))
        .child(stat(
            row.side,
            row.price.clone(),
            direction_class(Some(direction), convention).to_owned(),
        ))
        .child(stat(words.from_mid, row.distance.clone(), fg()))
        .child(stat(words.average_price, row.average_price.clone(), fg()))
        .child(stat(
            words.total,
            format!("{} · {}", row.base, row.quote),
            fg(),
        ))
        .into_element()
}

/// What a screen reader says of the level under the pointer.
pub(crate) fn spoken(words: &DepthLabels, row: &BookRowText) -> String {
    format!(
        "{} {}, {} {}, {} {}, {} {}, {}",
        row.side,
        row.price,
        words.from_mid,
        row.distance,
        words.average_price,
        row.average_price,
        words.total,
        row.base,
        row.quote
    )
}

/// Two-column rows of `(x, y)` points.
fn points(pts: &[(f64, f64)]) -> Rows {
    Rows::from_columns(
        pts.len(),
        [
            (SharedString::from("x"), pts.iter().map(|p| p.0).collect()),
            (SharedString::from("y"), pts.iter().map(|p| p.1).collect()),
        ],
    )
}

#[allow(clippy::too_many_arguments)]
fn chart(
    book: &Depth,
    s: &OrderBookSnapshot,
    bands: Option<&LiquidationLevels>,
    words: &'static DepthLabels,
    (bid, ask): (&'static str, &'static str),
    locale: Locale,
    label: Option<SharedString>,
    hovered: Signal<Option<u32>>,
    summary: Memo<Option<BookRowText>>,
    plot_width: f32,
) -> AnyElement {
    let levels = book.ascending();
    let (lowest, highest) = (
        levels.first().map_or(0.0, |l| l.2),
        levels.last().map_or(0.0, |l| l.2),
    );
    let mid = book.mid();
    let center = mid.unwrap_or(lowest.midpoint(highest));
    let reach = (center - lowest).max(highest - center);
    // One level alone spans nothing: give it a sliver of its price on each side.
    let half = if reach > 0.0 { reach } else { center * 0.001 } * 1.04;
    let (x_lo, x_hi) = (center - half, center + half);
    let top = book.max_cum_base() * HEADROOM;

    let side = |side: Side, color: &'static str| {
        let outline = points(&book.outline(side));
        [
            area()
                .data(Some(outline.clone()))
                .x(key("x"))
                .y1(key("y"))
                .y0(Some(AreaY0::Value(0.0)))
                .curve(Curve::Linear)
                .hover_dot_class(cls("hidden"))
                .app_class(owned(format!("fill-{color}/15")))
                .into_element(),
            line()
                .data(Some(outline))
                .x(key("x"))
                .y(key("y"))
                .curve(Curve::Linear)
                .hover_dot_class(cls("hidden"))
                .app_class(owned(format!("stroke-{color} stroke-2")))
                .into_element(),
        ]
    };

    let shown = bands.and_then(|l| {
        visible_bands(&liquidation_bands(l), x_lo, x_hi)
            .ok()
            .map(|v| (l, v))
    });
    let visible = shown.as_ref().map_or(&[][..], |(_, v)| v.as_slice());
    let band_marks: Vec<AnyElement> = visible
        .iter()
        .map(|b| {
            // 10% to 35% opacity by the band's share of the largest estimate.
            let alpha = 10 + (b.weight * 5.0).round() as u32 * 5;
            area()
                .data(Some(points(&[(b.low, top), (b.high, top)])))
                .x(key("x"))
                .y1(key("y"))
                .y0(Some(AreaY0::Value(0.0)))
                .curve(Curve::Linear)
                .hover_dot_class(cls("hidden"))
                .app_class(owned(format!("fill-warning/{alpha}")))
                .into_element()
        })
        .collect();

    let digits = s.price_digits;
    let price = move |v: f64| crypto_price_text(Some(v), digits, locale);
    // The labels along the top, most telling first: the spread, then the bands from the largest. One that would run
    // into a label kept before it, or past the plot, gives way.
    let mut fit = Fit::new(plot_width, x_lo, x_hi);
    let mut texts = Vec::new();
    if let (Some(mid), Some(spread)) = (mid, book.spread()) {
        let label = format!("{} {}", words.spread, price(spread));
        if fit.keeps(mid, &label) {
            texts.push(
                PlotText::new(label, mid, top)
                    .align(PlotTextAlign::Center)
                    .class(format!("rounded-sm bg-card px-1 {TICK}")),
            );
        }
    }
    if let Some((levels, _)) = &shown {
        let mut by_size: Vec<_> = visible.iter().collect();
        by_size.sort_by(|a, b| b.size.total_cmp(&a.size));
        for b in by_size {
            let (x, label) = (
                b.low.midpoint(b.high),
                liquidation_size_text(levels, b.size, locale),
            );
            if fit.keeps(x, &label) {
                texts.push(
                    PlotText::new(label, x, top)
                        .align(PlotTextAlign::Center)
                        .class("text-xs tabular-nums text-warning"),
                );
            }
        }
    }
    let center_line = mid.map(|mid| {
        line()
            .data(Some(points(&[(mid, 0.0), (mid, top)])))
            .x(key("x"))
            .y(key("y"))
            .curve(Curve::Linear)
            .hover_dot_class(cls("hidden"))
            .app_class(cls("stroke-muted-foreground"))
            .inline_style(dash())
    });
    let ticks: Vec<f64> = [Some(lowest), mid, Some(highest)]
        .into_iter()
        .flatten()
        .collect();
    let decimals = s.base_decimals;
    let rows = Rows::from_columns(
        levels.len(),
        [(
            SharedString::from("price"),
            levels.iter().map(|l| l.2).collect(),
        )],
    );
    plot()
        .data(rows)
        .x(key("price"))
        .x_scale(Some(Scale::Linear {
            domain: Some([x_lo, x_hi]),
            reverse: false,
        }))
        .y_scale(Some(Scale::Linear {
            domain: Some([0.0, top]),
            reverse: false,
        }))
        .accessibility_label(label)
        .accessibility_value(move || {
            summary.with(|row| {
                row.as_ref().map(|row| PlotAccessibilityValue {
                    text: Some(spoken(words, row).into()),
                    ..Default::default()
                })
            })
        })
        .cross_line_class(cls("w-px bg-muted-foreground"))
        .on_hover_change(move |index: &Option<u32>| hovered.set(*index))
        .app_class(cls("mr-14 mb-6 ml-8 h-52"))
        .child(grid().ticks(Some(4)).app_class(cls("stroke-border")))
        .children(band_marks)
        .children(side(Side::Bid, bid))
        .children(side(Side::Ask, ask))
        .children(center_line)
        .child(plot_label().texts(texts))
        .child(right_axis(move |v| amount_text(Some(v), decimals, locale)))
        .child(
            plot_axis()
                .tick_values(Some(ticks))
                .format(Some(TickFormat::from_fn(move |v, _| price(v).into())))
                .label_class(owned(format!("pt-2 {TICK}"))),
        )
        .into_element()
}
