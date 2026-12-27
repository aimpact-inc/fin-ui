//! `<KpiStrip snapshot={…} />`: a row of headline figures, each with its change and what the change compares with.

use nsh_core::prelude::*;

use super::common::delta_text;
use super::labels::{disclosures, labels};
pub use super::spec::{Kpi, KpiChange, KpiSnapshot};
use super::spec::{MissingReason, Unit, missing_reason};
use crate::base::{Locale, PriceConvention, info_cue, missing_value};
use crate::core::format::{Figure, NO_VALUE, format_change, format_figure};
use crate::core::layout::text_em;

/// The props of [`KpiStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KpiStripProps {
    /// The figures, as the data tool returned them.
    pub snapshot: Prop<KpiSnapshot>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The rows of `count` tiles: at most two rows of at most three, the first the fuller (4 is 2 + 2, 5 is 3 + 2). A narrow strip
/// breaks them further: see [`tile_width`].
#[must_use]
pub fn rows(count: usize) -> Vec<(usize, usize)> {
    let per_row = if count <= 3 { count } else { count.div_ceil(2) };
    if count <= per_row {
        vec![(0, count)]
    } else {
        vec![(0, per_row), (per_row, count)]
    }
}

/// The least width of a tile, in points: the strip's longest figure at `text-xl` (20) and the tile's padding. A row
/// too narrow for its tiles breaks, because a figure cut short reads as another figure.
pub(crate) fn tile_width(s: &KpiSnapshot, locale: Locale) -> f64 {
    let unit = s.unit.unwrap_or_default();
    let figure = |kpi: &Kpi| Figure::new(kpi.kind.measure(unit), kpi.value);
    let em = |kpi: &Kpi| text_em(&format_figure(figure(kpi), locale.format()));
    (s.items.iter().map(em).fold(0.0, f64::max) * 20.0 + 24.0).ceil()
}

fn tile(
    kpi: &Kpi,
    reason: Option<MissingReason>,
    unit: Unit,
    locale: Locale,
    convention: PriceConvention,
    width: f64,
) -> View {
    let measure = kpi.kind.measure(unit);
    let figure = format_figure(Figure::new(measure, kpi.value), locale.format());
    let blank = figure == NO_VALUE;
    let change = kpi
        .change
        .as_ref()
        .map(|c| format_change(measure, c.value, c.unit.into(), locale.format()));
    let vs = kpi
        .change
        .as_ref()
        .and_then(|c| c.vs.as_deref())
        .map(|vs| (labels(locale).compared_with)(vs));
    let mut value = text(figure).number_of_lines(1).app_class(Some(
        "self-stretch text-xl font-semibold text-foreground tabular-nums".into(),
    ));
    if blank {
        value = missing_value(value, locale.no_value()).label(locale.no_value());
    }
    view()
        .min_w(px(width as f32))
        .app_class(Some(
            "flex-1 basis-0 items-start gap-1 rounded-lg bg-muted px-3 py-2.5".into(),
        ))
        .child(
            text(kpi.label.clone())
                .number_of_lines(1)
                .app_class(Some("self-stretch text-xs text-muted-foreground".into())),
        )
        .child(match reason.filter(|_| blank) {
            Some(r) => view()
                .app_class(Some("flex-row items-center gap-1 self-stretch".into()))
                .child(value)
                .child(info_cue(disclosures(locale).missing(r)))
                .into_element(),
            None => value.into_element(),
        })
        .children(change.map(|c| delta_text(&c, locale, convention, "text-xs font-medium")))
        // "vs …" on a line of its own, so a long reference never pushes the change out of the tile.
        .children(vs.map(|vs| {
            text(vs)
                .number_of_lines(1)
                .app_class(Some("self-stretch text-xs text-muted-foreground".into()))
        }))
}

/// A strip of headline figures: the body of a `kpi_strip` widget (the app's frame holds its title and date).
#[component]
pub fn KpiStrip(props: KpiStripProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        props.snapshot.with(|s| {
            let unit = s.unit.unwrap_or_default();
            let width = tile_width(s, locale);
            view()
                .app_class(Some("gap-2".into()))
                .children(
                    s.currency
                        .clone()
                        .map(|c| text(c).app_class(Some("text-xs text-muted-foreground".into()))),
                )
                .children(
                    rows(s.items.len())
                        .into_iter()
                        .map(|(start, end)| {
                            view()
                                .app_class(Some("flex-row flex-wrap gap-2".into()))
                                .children(
                                    s.items[start..end]
                                        .iter()
                                        .enumerate()
                                        .map(|(i, kpi)| {
                                            let index = (start + i).to_string();
                                            let reason = missing_reason(
                                                s.missing_reasons.as_ref(),
                                                &["items", &index, "value"],
                                            );
                                            tile(kpi, reason, unit, locale, convention, width)
                                        })
                                        .collect::<Vec<_>>(),
                                )
                        })
                        .collect::<Vec<_>>(),
                )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::rows;

    #[test]
    fn rows_fill_the_first_line_first() {
        assert_eq!(rows(1), vec![(0, 1)]);
        assert_eq!(rows(3), vec![(0, 3)]);
        assert_eq!(rows(4), vec![(0, 2), (2, 4)]);
        assert_eq!(rows(5), vec![(0, 3), (3, 5)]);
        assert_eq!(rows(6), vec![(0, 3), (3, 6)]);
    }
}
