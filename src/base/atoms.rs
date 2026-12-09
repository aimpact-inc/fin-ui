//! Atoms an app uses on their own or inside table cells: a change badge, a sparkline, a range bar, a weight bar and a
//! sentiment tag.

use nsh_base::plot::{Curve, area, line, plot};
use nsh_core::{
    element::{RowAccessor, Rows},
    prelude::*,
};

use super::card::cls;
use super::{Locale, PriceConvention, direction_class, share_bar};
use crate::core::format::{Direction, format_percent_change_in, labels};

fn owned(classes: String) -> Option<SharedString> {
    Some(SharedString::from(classes))
}

/// What a [`DeltaBadge`]'s number is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DeltaUnit {
    /// A change in percent: `▲ +2.35%`.
    #[default]
    Percent,
    /// A change in percentage points: `▲ +1.2 pp`.
    Points,
}

/// The props of [`DeltaBadge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DeltaBadgeProps {
    /// The change; missing shows nothing.
    pub value: Prop<Option<f64>>,
    /// Percent or percentage points.
    #[prop(default)]
    pub unit: Prop<DeltaUnit>,
    /// The language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// A change with its mark and sign on a faint tint of its direction's color.
#[component]
pub fn DeltaBadge(props: DeltaBadgeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let mut change = format_percent_change_in(props.value.get(), locale.format());
        if props.unit.get() == DeltaUnit::Points {
            change.text = change.text.replace('%', labels(locale.format()).points);
        }
        let ink = direction_class(change.direction, convention);
        let tint = ink.replace("text-", "bg-");
        view()
            .app_class(owned(format!(
                "self-start rounded-md px-1.5 py-0.5 {tint}/15"
            )))
            .child(
                text(change.text)
                    .app_class(owned(format!("text-xs font-semibold tabular-nums {ink}"))),
            )
    })
}

/// The props of [`Sparkline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SparklineProps {
    /// Levels, oldest first.
    pub values: Prop<Vec<f64>>,
    /// Fill under the line.
    #[prop(default)]
    pub area: Prop<bool>,
    /// The language whose price colors it follows (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The direction from a series' first level to its last.
#[must_use]
pub fn trend_direction(values: &[f64]) -> Option<Direction> {
    let (first, last) = (values.first()?, values.last()?);
    Some(if last > first {
        Direction::Up
    } else if last < first {
        Direction::Down
    } else {
        Direction::Flat
    })
}

/// A small line in the color of its move from the first level to the last; the app's class sizes it (`h-6 w-16`).
#[component]
pub fn Sparkline(props: SparklineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let convention = PriceConvention::resolve(props.convention.get(), props.locale.get());
        props
            .values
            .with(|values| trend_line(values, props.area.get(), convention))
    })
}

/// A sparkline of `values` for a cell or a card: `h-6 w-16` unless the parent sizes it.
pub fn trend_line(values: &[f64], filled: bool, convention: PriceConvention) -> AnyElement {
    let color = direction_class(trend_direction(values), convention).trim_start_matches("text-");
    let rows = Rows::from_columns(
        values.len(),
        [
            (
                SharedString::from("i"),
                (0..values.len()).map(|i| i as f64).collect(),
            ),
            (SharedString::from("v"), values.to_vec()),
        ],
    );
    plot()
        .data(rows)
        .x(RowAccessor::key("i"))
        .y(RowAccessor::key("v"))
        .interactive(false)
        .app_class(cls("h-6 w-16"))
        .children(filled.then(|| {
            area()
                .curve(Curve::Linear)
                .app_class(owned(format!("fill-{color}/15")))
        }))
        .child(
            line()
                .curve(Curve::Linear)
                .app_class(owned(format!("stroke-{color} stroke-2"))),
        )
        .into_element()
}

/// The props of [`RangeBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RangeBarProps {
    /// The range's low end.
    pub low: Prop<f64>,
    /// The range's high end.
    pub high: Prop<f64>,
    /// Where the value sits.
    pub value: Prop<f64>,
    /// The words under the ends ("52-week low 98.20"); the bare numbers when not given.
    pub low_label: Prop<Option<SharedString>>,
    /// The words under the high end.
    pub high_label: Prop<Option<SharedString>>,
    /// The language of the numbers (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// Where `value` sits between `low` and `high`, 0–1.
#[must_use]
pub fn position(low: f64, high: f64, value: f64) -> f32 {
    if high > low {
        ((value - low) / (high - low)).clamp(0.0, 1.0) as f32
    } else {
        0.5
    }
}

/// A track from low to high, tinted up to the value, with a tick at it and the ends' words below.
#[component]
pub fn RangeBar(props: RangeBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let (low, high) = (props.low.get(), props.high.get());
        let at = position(low, high, props.value.get());
        let number = |v: f64| crate::cards::data::price_text(Some(v), locale);
        range_track(
            at,
            props
                .low_label
                .get()
                .map_or_else(|| number(low), |l| l.to_string()),
            props
                .high_label
                .get()
                .map_or_else(|| number(high), |l| l.to_string()),
        )
    })
}

/// A range bar filled to `at` (0–1) with `low` and `high` written under its ends.
pub fn range_track(at: f32, low: String, high: String) -> View {
    view()
        .app_class(cls("gap-1"))
        .child(
            view()
                .app_class(cls("h-3 flex-row items-center"))
                .child(
                    view()
                        .flex_grow(at)
                        .app_class(cls("h-1.5 rounded-l-full bg-chart-1/30")),
                )
                .child(view().app_class(cls("h-3 w-0.5 rounded-full bg-foreground")))
                .child(
                    view()
                        .flex_grow(1.0 - at)
                        .app_class(cls("h-1.5 rounded-r-full bg-muted")),
                ),
        )
        .child(
            view()
                .app_class(cls("flex-row justify-between"))
                .child(text(low).app_class(cls("text-xs tabular-nums text-muted-foreground")))
                .child(text(high).app_class(cls("text-xs tabular-nums text-muted-foreground"))),
        )
}

/// The props of [`WeightBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WeightBarProps {
    /// The share, in percent of a full bar.
    pub percent: Prop<f64>,
}

/// A share of a whole as a thin bar in the first chart color; the app's class sets its width.
#[component]
pub fn WeightBar(props: WeightBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || share_bar(props.percent.get(), "bg-chart-1", "flex-1"))
}

/// How news or a signal reads for the holder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum Tilt {
    /// Good news.
    Positive,
    /// Neither.
    #[default]
    Neutral,
    /// Bad news.
    Negative,
}

/// The props of [`SentimentTag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SentimentTagProps {
    /// How it reads.
    #[prop(default)]
    pub tilt: Prop<Tilt>,
    /// The language (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color good news takes (a rise's); the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// A tag reading positive, neutral or negative, tinted as a rise, nothing, or a fall.
pub fn tilt_tag(tilt: Tilt, locale: Locale, convention: PriceConvention) -> View {
    let (word, direction) = match (tilt, locale) {
        (Tilt::Positive, Locale::En) => ("Positive", Direction::Up),
        (Tilt::Positive, _) => ("利好", Direction::Up),
        (Tilt::Negative, Locale::En) => ("Negative", Direction::Down),
        (Tilt::Negative, Locale::ZhHans) => ("利空", Direction::Down),
        (Tilt::Negative, _) => ("利淡", Direction::Down),
        (Tilt::Neutral, Locale::En) => ("Neutral", Direction::Flat),
        (Tilt::Neutral, _) => ("中性", Direction::Flat),
    };
    let (ink, tint) = if direction == Direction::Flat {
        ("text-muted-foreground".to_owned(), "bg-muted".to_owned())
    } else {
        let ink = direction_class(Some(direction), convention);
        (
            ink.to_owned(),
            format!("{}/15", ink.replace("text-", "bg-")),
        )
    };
    view()
        .app_class(owned(format!("self-start rounded-md px-1.5 py-0.5 {tint}")))
        .child(text(word).app_class(owned(format!("text-xs font-medium {ink}"))))
}

/// A sentiment tag as a component.
#[component]
pub fn SentimentTag(props: SentimentTagProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        tilt_tag(
            props.tilt.get(),
            locale,
            PriceConvention::resolve(props.convention.get(), locale),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_position_is_clamped() {
        assert_eq!(position(98.2, 156.8, 127.5), 0.5);
        assert_eq!(position(1.0, 2.0, 5.0), 1.0);
        assert_eq!(position(2.0, 2.0, 2.0), 0.5);
    }

    #[test]
    fn a_trend_reads_first_to_last() {
        assert_eq!(trend_direction(&[1.0, 3.0, 2.0]), Some(Direction::Up));
        assert_eq!(trend_direction(&[]), None);
    }
}
