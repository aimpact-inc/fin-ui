//! `<ChipDistribution>`: a security's cost-basis distribution as horizontal bars by price, the holdings bought below
//! the current price in a rise's color and the rest in a fall's, with the current price and the average cost marked.

use nsh_core::{SvgPaint, prelude::*};

use super::depth::{side_colors, stat};
use super::finance::{TICK, caption, cls, owned};
use crate::base::{Locale, PriceConvention};
use crate::cards::data::{ChipModel, chip_model, crypto_price_text};
use crate::cards::labels::chips;
use crate::cards::spec::ChipDistributionSnapshot;
use crate::core::chips::Chips;
use crate::core::format::NO_VALUE;

/// The props of [`ChipDistribution`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipDistributionProps {
    /// The distribution, as the data tool returned it.
    pub snapshot: Prop<ChipDistributionSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default. Holdings in profit take a rise's, the rest a fall's.
    pub convention: Prop<Option<PriceConvention>>,
    /// What screen readers say of the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The plot's height, `h-56`, in points.
const PLOT_HEIGHT: f32 = 224.0;
/// The width kept at the right for the price labels, `w-16`, in points.
const AXIS_WIDTH: f32 = 64.0;
/// A price label's height (`text-xs`), in points.
const LABEL_HEIGHT: f32 = 16.0;

/// Half a level's average step, the padding beyond each end of the plot; 1% of the price for a single level.
fn half_step(chips: &Chips) -> f64 {
    let (first, last) = (
        chips.levels[0].price,
        chips.levels[chips.levels.len() - 1].price,
    );
    if chips.levels.len() > 1 {
        (last - first) / (chips.levels.len() - 1) as f64 / 2.0
    } else {
        first * 0.01
    }
}

/// The price range the plot spans: the levels and the current price, `half_step` beyond each end.
fn domain(chips: &Chips) -> (f64, f64) {
    let half = half_step(chips);
    (
        chips.levels[0].price.min(chips.price) - half,
        chips.levels[chips.levels.len() - 1].price.max(chips.price) + half,
    )
}

/// The y of `price` in a plot `height` tall spanning `(low, high)`, the high price at the top.
fn y_of((low, high): (f64, f64), height: f32, price: f64) -> f32 {
    ((high - price) / (high - low)) as f32 * height
}

/// The prices' currency, the share of the holdings in profit, the average cost and the current price over the bars,
/// by price, the current price a solid line and the average cost a dashed one. A distribution the core rejects draws
/// the blank mark.
#[component]
pub fn ChipDistribution(props: ChipDistributionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let width = signal(0.0_f32);
    let model = computed(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| chip_model(s, locale))
    });
    dynamic(move || {
        let locale = props.locale.get();
        let words = chips(locale);
        let (up, down) = side_colors(PriceConvention::resolve(props.convention.get(), locale));
        model.with(|model| match model {
            Ok(model) => view()
                .app_class(cls("gap-2"))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap items-baseline gap-x-3 gap-y-1"))
                        .child(caption(props.snapshot.with(|s| s.currency.clone())))
                        .child(stat(
                            words.profitable,
                            model.profitable.clone(),
                            format!("text-{up}"),
                        ))
                        .child(stat(
                            words.average_cost,
                            model.average_cost.clone(),
                            "text-foreground".to_owned(),
                        ))
                        .child(stat(
                            words.price,
                            model.price.clone(),
                            "text-foreground".to_owned(),
                        )),
                )
                .child(plot(
                    model,
                    (up, down),
                    width,
                    props.snapshot.with(|s| s.price_digits),
                    locale,
                    props.accessibility_label.get(),
                ))
                .into_element(),
            Err(_) => caption(NO_VALUE).into_element(),
        })
    })
}

/// A canvas in a view with `class`, painting `draw` once the plot has a width.
fn layer(
    class: String,
    width: Signal<f32>,
    draw: impl Fn(Painter, f32) -> Painter + 'static,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .app_class(owned(class))
        .child(
            canvas(move || {
                let p = Painter::new()
                    .fill_style_from_view(SvgPaint::CurrentColor)
                    .stroke_style_from_view(SvgPaint::CurrentColor)
                    .line_width(px(1.0));
                draw(p, width.get())
            })
            .absolute()
            .inset_0(),
        )
}

/// The bars of the levels `profit` selects (below the current price, or not), from the left edge.
fn bars(chips: &Chips, profit: bool, p: Painter, width: f32) -> Painter {
    let bars_width = (width - AXIS_WIDTH).max(0.0);
    let span = domain(chips);
    // Bars sit at their prices, so the narrowest gap between levels, projected into the plot, bounds their thickness:
    // uneven levels, or a current price far outside them, leave less room than an even share of the height. A single
    // level spans the padding `domain` gives it. A point is kept between bars when there is room for one.
    let step = chips.min_step().unwrap_or_else(|| 2.0 * half_step(chips));
    let pitch = (step / (span.1 - span.0)) as f32 * PLOT_HEIGHT * 0.9;
    let thickness = (if pitch > 3.0 { pitch - 1.0 } else { pitch }).max(1.0);
    chips
        .levels
        .iter()
        .filter(|l| (l.price < chips.price) == profit)
        .fold(p.global_alpha(0.7), |p, l| {
            let length = (l.share / chips.max_share) as f32 * bars_width;
            p.fill_rect(
                px(0.0),
                px(y_of(span, PLOT_HEIGHT, l.price) - thickness / 2.0),
                px(length.max(1.0)),
                px(thickness),
            )
        })
}

/// A horizontal line across the bars at `price`, dashed or solid.
fn level_line(chips: &Chips, price: f64, dashed: bool, p: Painter, width: f32) -> Painter {
    let y = y_of(domain(chips), PLOT_HEIGHT, price).round() + 0.5;
    let p = if dashed {
        p.line_dash(&[px(4.0), px(3.0)])
    } else {
        p
    };
    p.begin_path()
        .move_to(px(0.0), px(y))
        .line_to(px((width - AXIS_WIDTH + 4.0).max(0.0)), px(y))
        .stroke()
}

/// The bars, the two lines and the price labels at the right: the current price, the average cost when clear of it,
/// and the highest and lowest levels when clear of both.
fn plot(
    model: &ChipModel,
    (up, down): (&'static str, &'static str),
    width: Signal<f32>,
    digits: u16,
    locale: Locale,
    label: Option<SharedString>,
) -> View {
    let chips = model.chips.clone();
    let span = domain(&chips);
    let y = |price: f64| y_of(span, PLOT_HEIGHT, price);
    let mut kept: Vec<f32> = Vec::new();
    let mut labels = Vec::new();
    let mut place = |price: f64, text_class: &'static str| {
        let top = (y(price) - LABEL_HEIGHT / 2.0).clamp(0.0, PLOT_HEIGHT - LABEL_HEIGHT);
        if kept.iter().all(|k| (k - top).abs() >= LABEL_HEIGHT) {
            kept.push(top);
            labels.push(
                text(crypto_price_text(Some(price), digits, locale))
                    .absolute()
                    .right(px(0.0))
                    .top(px(top))
                    .whitespace_nowrap()
                    .app_class(cls(text_class)),
            );
        }
    };
    place(
        chips.price,
        "text-xs font-medium tabular-nums text-foreground",
    );
    place(chips.average_cost, TICK);
    place(chips.levels[chips.levels.len() - 1].price, TICK);
    place(chips.levels[0].price, TICK);

    let (profit, loss, now, average) = (chips.clone(), chips.clone(), chips.clone(), chips);
    view()
        .relative()
        .h(px(PLOT_HEIGHT))
        .accessible(true)
        .label(move || label.clone().unwrap_or_default())
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(layer(format!("fill-{up}"), width, move |p, w| {
            bars(&profit, true, p, w)
        }))
        .child(layer(format!("fill-{down}"), width, move |p, w| {
            bars(&loss, false, p, w)
        }))
        .child(layer(
            "stroke-muted-foreground".to_owned(),
            width,
            move |p, w| level_line(&average, average.average_cost, true, p, w),
        ))
        .child(layer("stroke-foreground".to_owned(), width, move |p, w| {
            level_line(&now, now.price, false, p, w)
        }))
        .children(labels)
}
