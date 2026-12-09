//! `<MetricCompareCard>`: one tile per metric the props pick: the current figure, the previous one and the change.

use nsh_core::prelude::*;

use super::common::{caption, cls, delta_text, value_text};
use super::data::{metric_figure, period_text};
use super::labels::{disclosures, labels};
use super::spec::{MetricCompareProps, MetricCompareSnapshot, missing_reason};
use crate::base::{Locale, PriceConvention, info_cue};
use crate::core::format::{Comparison, NO_VALUE, format_difference, format_figure};

/// The props of [`MetricCompareCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MetricCompareCardProps {
    /// The figures, as the data tool returned them.
    pub snapshot: Prop<MetricCompareSnapshot>,
    /// The Bot's choice of metrics and title.
    pub props: Prop<MetricCompareProps>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Tiles of current and previous figures with their change.
#[component]
pub fn MetricCompareCard(props: MetricCompareCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let words = labels(locale);
        let picked = props.props.with(|p| p.metrics.clone());
        props.snapshot.with(|s| {
            let heading = [
                Some(words.reports.get(s.report_kind).to_owned()),
                Some(period_text(&s.current, locale)),
                s.previous.as_ref().map(|p| period_text(p, locale)),
                Some(s.currency.to_string()),
            ]
            .into_iter()
            .flatten()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
            let period = s.previous.as_ref().map_or_else(
                || words.columns.previous.to_owned(),
                |p| period_text(p, locale),
            );
            let tiles = picked
                .iter()
                .filter_map(|id| s.metrics.iter().find(|m| &m.id == id))
                .map(|metric| {
                    let values = s.values.0.get(metric.id.as_ref());
                    let current = values.and_then(|v| v.current);
                    let before = values.and_then(|v| v.previous);
                    let measure = metric_figure(metric.kind, Some(s.unit), None).measure;
                    let change = format_difference(
                        Comparison::new(measure, current, before),
                        locale.format(),
                    );
                    let figure = format_figure(
                        metric_figure(metric.kind, Some(s.unit), current),
                        locale.format(),
                    );
                    let earlier = format_figure(
                        metric_figure(metric.kind, Some(s.unit), before),
                        locale.format(),
                    );
                    let earlier_line = (words.labelled)(&period, &earlier);
                    let mut earlier_text = caption(earlier_line);
                    if earlier == NO_VALUE {
                        earlier_text =
                            earlier_text.label((words.labelled)(&period, locale.no_value()));
                    }
                    let reasons = s.missing_reasons.as_ref();
                    let cue = |figure: &str, member: &str| {
                        (figure == NO_VALUE)
                            .then(|| missing_reason(reasons, &["values", &metric.id, member]))
                            .flatten()
                            .map(|r| info_cue(disclosures(locale).missing(r)))
                    };
                    let current_cue = cue(&figure, "current");
                    let earlier_cue = cue(&earlier, "previous");
                    view()
                        .app_class(cls(
                            "min-w-32 flex-1 items-start gap-1 rounded-lg bg-muted px-3 py-2.5",
                        ))
                        .child(
                            text(metric.label.clone())
                                .number_of_lines(1)
                                .app_class(cls("text-xs text-muted-foreground")),
                        )
                        .child(
                            view()
                                .app_class(cls("flex-row items-center gap-1"))
                                .child(
                                    value_text(
                                        figure,
                                        "text-lg font-semibold text-foreground tabular-nums",
                                        locale,
                                    )
                                    .number_of_lines(1),
                                )
                                .children(current_cue),
                        )
                        .child(
                            view()
                                .app_class(cls("flex-row items-center gap-1"))
                                .child(earlier_text)
                                .children(earlier_cue),
                        )
                        .child(delta_text(&change, locale, convention, "text-xs"))
                })
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-2"))
                .child(caption(heading))
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-2"))
                        .children(tiles),
                )
        })
    })
}
