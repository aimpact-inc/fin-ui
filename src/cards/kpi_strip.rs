//! `<KpiStrip snapshot={…} />`: a row of headline figures, each with its change and what the change compares with.

use nsh_core::prelude::*;

use super::spec::{ChangeKind, MetricKind, Unit};
use crate::base::{Locale, PriceConvention, card, delta};
use crate::core::format::{Figure, NO_VALUE, format_change, format_figure};

/// A KPI's change, as the data tool computed it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KpiChange {
    /// The change; missing when the tool has none.
    pub value: Option<f64>,
    /// How `value` is given.
    pub unit: ChangeKind,
    /// What it compares with, such as "Q3 2026" or "consensus".
    pub vs: Option<SharedString>,
}

/// One headline figure.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct Kpi {
    /// Unique in the snapshot.
    pub id: SharedString,
    /// The label as the data tool wrote it.
    pub label: SharedString,
    pub kind: MetricKind,
    /// The value; missing shows a blank, never a made-up figure.
    pub value: Option<f64>,
    pub change: Option<KpiChange>,
}

/// The figures and the date they are from.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct KpiSnapshot {
    /// The data's date (ISO), shown in the footnote.
    pub as_of: SharedString,
    /// ISO 4217 code of the amounts.
    pub currency: Option<SharedString>,
    /// The scale of the amounts (one by default).
    pub unit: Option<Unit>,
    /// One to six figures, in the tool's order.
    pub items: Vec<Kpi>,
}

/// The props of [`KpiStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KpiStripProps {
    /// The figures, as the data tool returned them.
    pub snapshot: Prop<KpiSnapshot>,
    /// The card's title.
    pub title: Prop<Option<SharedString>>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// The rows of `count` tiles: at most two rows of at most three, the first the fuller (4 is 2 + 2, 5 is 3 + 2).
#[must_use]
pub fn rows(count: usize) -> Vec<(usize, usize)> {
    let per_row = if count <= 3 { count } else { count.div_ceil(2) };
    if count <= per_row {
        vec![(0, count)]
    } else {
        vec![(0, per_row), (per_row, count)]
    }
}

fn tile(kpi: &Kpi, unit: Unit, locale: Locale, convention: PriceConvention) -> View {
    let measure = kpi.kind.measure(unit);
    let figure = format_figure(Figure::new(measure, kpi.value), locale.format());
    let blank = figure == NO_VALUE;
    let change = kpi
        .change
        .as_ref()
        .map(|c| format_change(measure, c.value, c.unit.into(), locale.format()));
    let vs = kpi.change.as_ref().and_then(|c| c.vs.clone());
    let mut value = text(figure).number_of_lines(1).app_class(Some(
        "self-stretch text-xl font-semibold text-foreground tabular-nums".into(),
    ));
    if blank {
        value = value.label(match locale {
            Locale::En => "No value",
            Locale::ZhHans => "无数据",
            Locale::ZhHant => "無資料",
        });
    }
    view()
        .app_class(Some(
            "flex-1 basis-0 items-start gap-1 rounded-lg bg-muted px-3 py-2.5".into(),
        ))
        .child(
            text(kpi.label.clone())
                .number_of_lines(1)
                .app_class(Some("self-stretch text-xs text-muted-foreground".into())),
        )
        .child(value)
        .child(
            view()
                .app_class(Some("flex-row flex-wrap items-baseline gap-x-1.5".into()))
                .children(change.map(|c| delta(&c, convention, "text-xs font-medium")))
                .children(vs.map(|vs| {
                    text(vs)
                        .number_of_lines(1)
                        .app_class(Some("text-xs text-muted-foreground".into()))
                })),
        )
}

/// A strip of headline figures in a card.
#[component]
pub fn KpiStrip(props: KpiStripProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        props.snapshot.with(|s| {
            let unit = s.unit.unwrap_or_default();
            let body = view()
                .role(AccessibilityRole::None)
                .app_class(Some("gap-2".into()))
                .children(
                    rows(s.items.len())
                        .into_iter()
                        .map(|(start, end)| {
                            view().app_class(Some("flex-row gap-2".into())).children(
                                s.items[start..end]
                                    .iter()
                                    .map(|kpi| tile(kpi, unit, locale, convention))
                                    .collect::<Vec<_>>(),
                            )
                        })
                        .collect::<Vec<_>>(),
                );
            card(
                props.title.get(),
                s.currency.clone(),
                body,
                locale.as_of(&s.as_of).into(),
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
