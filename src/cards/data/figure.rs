use crate::base::Locale;
use crate::cards::labels::figures;
use crate::cards::spec::{FigureChipSnapshot, MetricKind};
use crate::core::format::{Delta, Direction, Figure, Measure, format_change, format_figure};

/// What a figure chip writes, on screen and in print: its value, its move with mark and sign, its time, and the
/// sentence a screen reader hears in their place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FigureText {
    /// The figure, its currency after it when it is money.
    pub value: String,
    /// The move, when the tool reported one.
    pub change: Option<Delta>,
    /// The figure's date, or its UTC instant to the minute.
    pub as_of: String,
    /// What the figure is of, its value, its move in words and its time.
    pub spoken: String,
}

/// The figure's measure: an amount in its unit (one when the Host let none through), else its kind's.
#[must_use]
pub fn figure_measure(snapshot: &FigureChipSnapshot) -> Measure {
    snapshot.kind.measure(snapshot.unit.unwrap_or_default())
}

/// The figure's currency, written only after money: an amount or a per-share figure.
#[must_use]
pub fn figure_currency(snapshot: &FigureChipSnapshot) -> Option<&str> {
    let money = matches!(snapshot.kind, MetricKind::Amount | MetricKind::PerShare);
    snapshot.currency.as_deref().filter(|_| money)
}

/// A figure chip's texts in `locale`.
#[must_use]
pub fn figure_text(snapshot: &FigureChipSnapshot, locale: Locale) -> FigureText {
    let words = figures(locale);
    let measure = figure_measure(snapshot);
    let figure = format_figure(Figure::new(measure, Some(snapshot.value)), locale.format());
    let value = match figure_currency(snapshot) {
        Some(currency) => format!("{figure} {currency}"),
        None => figure,
    };
    let change = snapshot
        .change
        .as_ref()
        .map(|c| format_change(measure, Some(c.value), c.kind.into(), locale.format()));
    let as_of = Locale::date(&snapshot.as_of);
    let spoken_value = match &change {
        Some(delta) => {
            let size = |d: Direction| delta.text.strip_prefix(d.mark()).unwrap_or(&delta.text);
            let moved = match delta.direction {
                Some(Direction::Up) => (words.up)(size(Direction::Up)),
                Some(Direction::Down) => (words.down)(size(Direction::Down)),
                Some(Direction::Flat) | None => words.flat.to_owned(),
            };
            (words.moved)(&value, &moved)
        }
        None => value.clone(),
    };
    let spoken = (words.sentence)(&snapshot.label, &spoken_value, &as_of);
    FigureText {
        value,
        change,
        as_of,
        spoken,
    }
}
