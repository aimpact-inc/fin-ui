use super::{
    cell_text, figure_currency, figure_measure, figure_text, is_base_cell, kpi_change, kpi_figure,
    metric_figure, period_label, period_text, reference_change, relative_change, security_fields,
    security_name,
};
use crate::base::Locale;
use crate::cards::{labels::labels, spec::*};
use crate::core::format::{
    AmountUnit, Comparison, Figure, Measure, NO_VALUE, figure_value, format_difference,
    format_figure, format_percent_change_in,
};
use nsh_core::prelude::SharedString;

/// The snapshot and display props used to build a finance item's Data tables.
#[derive(Debug, Clone, Copy)]
pub enum FinanceItem<'a> {
    /// Metric comparison.
    MetricCompare(&'a MetricCompareProps, &'a MetricCompareSnapshot),
    /// Statement chart.
    StatementChart(&'a StatementChartProps, &'a StatementChartSnapshot),
    /// Closing price chart.
    PriceChart(&'a PriceChartProps, &'a PriceChartSnapshot),
    /// OHLCV chart.
    PriceTrend(&'a PriceTrendProps, &'a PriceTrendSnapshot),
    /// Relative performance.
    RelativeTrend(&'a RelativeTrendProps, &'a RelativeTrendSnapshot),
    /// Financial trend.
    FinancialTrend(&'a FinancialTrendProps, &'a FinancialTrendSnapshot),
    /// Disclosed holdings.
    Shareholding(&'a ShareholdingProps, &'a ShareholdingSnapshot),
    /// Peer comparison.
    PeerComparison(&'a PeerComparisonProps, &'a PeerComparisonSnapshot),
    /// Company metric table.
    MetricTable(&'a MetricTableProps, &'a MetricTableSnapshot),
    /// Corporate events.
    EventTimeline(&'a EventTimelineProps, &'a EventTimelineSnapshot),
    /// Watchlist changes.
    ChangeList(&'a ChangeListProps, &'a ChangeListSnapshot),
    /// Headline figures.
    KpiStrip(&'a KpiStripProps, &'a KpiSnapshot),
    /// Valuation sensitivity grid.
    ValuationSensitivity(
        &'a ValuationSensitivityProps,
        &'a ValuationSensitivitySnapshot,
    ),
    /// One verified figure.
    FigureChip(&'a FigureChipProps, &'a FigureChipSnapshot),
    /// A security's profile.
    SecuritySummary(&'a SecuritySummaryProps, &'a SecuritySummarySnapshot),
    /// One period's flows between the lines of a statement.
    StatementSankey(&'a StatementSankeyProps, &'a StatementSankeySnapshot),
    /// Sectors' moves and net inflows.
    SectorMap(&'a SectorMapProps, &'a SectorMapSnapshot),
}

impl FinanceItem<'_> {
    /// The data source the snapshot names, as the data tool gave it.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        match self {
            Self::MetricCompare(_, s) => s.source.as_deref(),
            Self::StatementChart(_, s) => s.source.as_deref(),
            Self::PriceChart(_, s) => s.source.as_deref(),
            Self::PriceTrend(_, s) => s.source.as_deref(),
            Self::RelativeTrend(_, s) => s.source.as_deref(),
            Self::FinancialTrend(_, s) => s.source.as_deref(),
            Self::Shareholding(_, s) => s.source.as_deref(),
            Self::PeerComparison(_, s) => s.source.as_deref(),
            Self::MetricTable(_, s) => s.source.as_deref(),
            Self::EventTimeline(_, s) => s.source.as_deref(),
            Self::ChangeList(_, s) => s.source.as_deref(),
            Self::KpiStrip(_, s) => s.source.as_deref(),
            Self::ValuationSensitivity(_, s) => s.source.as_deref(),
            Self::FigureChip(_, s) => s.source.as_deref(),
            Self::SecuritySummary(_, s) => s.source.as_deref(),
            Self::StatementSankey(_, s) => s.source.as_deref(),
            Self::SectorMap(_, s) => s.source.as_deref(),
        }
    }
}

/// One Data table cell, including its display and CSV representations.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataCell {
    /// Display text.
    pub text: String,
    /// Whether the column contains figures.
    pub numeric: bool,
    /// Whether the column should have room for longer text.
    pub wide: bool,
    /// Unscaled number when the cell displays a single unqualified figure.
    pub value: Option<f64>,
    /// A second, quieter line under the text: the date a metric table's row or cell is as of.
    pub note: Option<String>,
}

/// The title, header and rows of a finance Data table.
#[derive(Debug, Clone, PartialEq)]
pub struct DataTableModel {
    /// The table title.
    pub title: String,
    /// Column headings and layout flags.
    pub header: Vec<DataCell>,
    /// Display rows with column layout flags copied onto each cell.
    pub rows: Vec<Vec<DataCell>>,
    /// The line naming where the data is from ("Source: HKEX filings"), when the snapshot names its source.
    pub source: Option<String>,
}

pub(super) fn text(text: impl Into<String>) -> DataCell {
    DataCell {
        text: text.into(),
        ..DataCell::default()
    }
}

pub(super) fn numeric(label: impl Into<String>) -> DataCell {
    DataCell {
        numeric: true,
        ..text(label)
    }
}

pub(super) fn wide(label: &str) -> DataCell {
    DataCell {
        wide: true,
        ..text(label)
    }
}

fn figure_cell(figure: Figure, locale: Locale) -> DataCell {
    DataCell {
        text: format_figure(figure, locale.format()),
        value: figure_value(figure),
        ..DataCell::default()
    }
}

pub(super) fn table(
    title: String,
    header: Vec<DataCell>,
    mut rows: Vec<Vec<DataCell>>,
) -> DataTableModel {
    for row in &mut rows {
        for (cell, column) in row.iter_mut().zip(&header) {
            cell.numeric = column.numeric;
            cell.wide = column.wide;
        }
    }
    DataTableModel {
        title,
        header,
        rows,
        source: None,
    }
}

pub(super) fn title<'a>(given: &'a Option<SharedString>, default: &'a str) -> &'a str {
    given
        .as_ref()
        .map(SharedString::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(default)
}

fn in_currency(kind: MetricKind) -> bool {
    matches!(kind, MetricKind::Amount | MetricKind::PerShare)
}

impl MetricTableSnapshot {
    fn cell(&self, id: &str, code: &str) -> Option<&MetricTableCell> {
        self.cells.0.get(id)?.0.get(code)?.as_ref()
    }
}

/// Builds a metric table. A row's most common date shows once under the metric (unless it is the snapshot's own);
/// a cell of another date shows that date alone under its figure (the narrow column has no room for "as of").
#[must_use]
pub fn metric_table_model(
    props: &MetricTableProps,
    snapshot: &MetricTableSnapshot,
    locale: Locale,
) -> DataTableModel {
    let labels = labels(locale);
    let header = std::iter::once(wide(labels.columns.metric))
        .chain(snapshot.companies.iter().map(|company| {
            let code = company.code.as_str();
            let label = match company.currency.as_deref().filter(|s| !s.is_empty()) {
                Some(currency) => (labels.qualified)(code, currency),
                None => code.to_owned(),
            };
            numeric(label)
        }))
        .collect();
    let rows = snapshot
        .metrics
        .iter()
        .map(|metric| {
            let cells: Vec<_> = snapshot
                .companies
                .iter()
                .map(|company| snapshot.cell(&metric.id, &company.code))
                .collect();
            let common = common_date(cells.iter().flatten().map(|c| c.as_of.as_str()));
            let label = DataCell {
                note: common
                    .filter(|d| *d != snapshot.as_of.as_str())
                    .map(|d| (labels.cell_as_of)(d)),
                ..text(metric.label.as_str())
            };
            std::iter::once(label)
                .chain(cells.iter().map(|cell| {
                    let shown = figure_cell(
                        metric_figure(metric.kind, snapshot.unit, cell.map(|c| c.value)),
                        locale,
                    );
                    match cell {
                        Some(c) if Some(c.as_of.as_str()) != common => DataCell {
                            note: Some(c.as_of.to_string()),
                            ..shown
                        },
                        _ => shown,
                    }
                }))
                .collect()
        })
        .collect();
    table(
        title(&props.title, labels.components.metric_table).to_owned(),
        header,
        rows,
    )
}

/// The date most of `dates` share; the latest of those tied.
fn common_date<'a>(dates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for date in dates {
        match counts.iter_mut().find(|(d, _)| *d == date) {
            Some((_, n)) => *n += 1,
            None => counts.push((date, 1)),
        }
    }
    counts
        .into_iter()
        .max_by_key(|&(d, n)| (n, d))
        .map(|(d, _)| d)
}

/// Builds the Data tables for a finance item, each with the item's source line when its snapshot names a source.
#[must_use]
pub fn finance_tables(item: FinanceItem<'_>, locale: Locale) -> Vec<DataTableModel> {
    let source = item.source().map(|name| locale.source(name));
    let mut tables = item_tables(item, locale);
    for table in &mut tables {
        table.source.clone_from(&source);
    }
    tables
}

fn item_tables(item: FinanceItem<'_>, locale: Locale) -> Vec<DataTableModel> {
    let labels = labels(locale);
    let columns = &labels.columns;
    let components = &labels.components;
    let per_share = |value| figure_cell(Figure::new(Measure::PerShare, value), locale);
    let amount = |value| figure_cell(Figure::new(Measure::Amount(AmountUnit::One), value), locale);
    let count = |value: u64| figure_cell(Figure::new(Measure::Count, Some(value as f64)), locale);
    let percent = |value| figure_cell(Figure::new(Measure::Percent, Some(value)), locale);
    let metric_cell = |kind, unit, value| figure_cell(metric_figure(kind, unit, value), locale);

    match item {
        FinanceItem::MetricCompare(props, snapshot) => {
            let title = title(&props.title, components.metric_compare);
            let unit = Some(snapshot.unit);
            let previous = snapshot.previous.as_ref().map_or_else(
                || columns.previous.to_owned(),
                |period| period_text(period, locale),
            );
            let rows = props
                .metrics
                .iter()
                .flat_map(|id| {
                    snapshot
                        .metrics
                        .iter()
                        .filter(move |metric| metric.id == *id)
                })
                .map(|metric| {
                    let values = snapshot.values.0.get(metric.id.as_str());
                    let current = values.and_then(|values| values.current);
                    let previous = values.and_then(|values| values.previous);
                    let change = format_difference(
                        Comparison::new(metric.kind.measure(snapshot.unit), current, previous),
                        locale.format(),
                    );
                    vec![
                        text(metric.label.as_str()),
                        metric_cell(metric.kind, unit, current),
                        metric_cell(metric.kind, unit, previous),
                        text(change.text),
                    ]
                })
                .collect();
            vec![table(
                [
                    title,
                    labels.reports.get(snapshot.report_kind),
                    &snapshot.currency,
                ]
                .join(" · "),
                vec![
                    wide(columns.metric),
                    numeric(period_text(&snapshot.current, locale)),
                    numeric(previous),
                    numeric(columns.change),
                ],
                rows,
            )]
        }
        FinanceItem::StatementChart(props, snapshot) => {
            let title = title(&props.title, components.statement_chart);
            let header = std::iter::once(wide(columns.metric))
                .chain(snapshot.periods.iter().map(|period| {
                    numeric(period_label(period.period_type, &period.period_end, locale))
                }))
                .collect();
            let rows = snapshot
                .metrics
                .iter()
                .map(|metric| {
                    std::iter::once(text(metric.label.as_str()))
                        .chain(snapshot.periods.iter().map(|period| {
                            let value = period.metrics.0.get(metric.id.as_str()).copied().flatten();
                            metric_cell(MetricKind::Amount, Some(snapshot.unit), value)
                        }))
                        .collect()
                })
                .collect();
            vec![table(
                [
                    title,
                    labels.reports.get(snapshot.report_kind.into()),
                    &snapshot.currency,
                ]
                .join(" · "),
                header,
                rows,
            )]
        }
        FinanceItem::PriceChart(props, snapshot) => vec![table(
            [
                title(&props.title, components.price_chart),
                &snapshot.currency,
            ]
            .join(" · "),
            vec![text(columns.date), numeric(columns.close)],
            snapshot
                .points
                .iter()
                .map(|point| vec![text(point.0.as_str()), per_share(Some(point.1))])
                .collect(),
        )],
        FinanceItem::PriceTrend(props, snapshot) => vec![table(
            [
                title(&props.title, components.price_trend),
                &snapshot.currency,
            ]
            .join(" · "),
            std::iter::once(text(columns.date))
                .chain(
                    [
                        columns.open,
                        columns.high,
                        columns.low,
                        columns.close,
                        columns.volume,
                    ]
                    .map(numeric),
                )
                .collect(),
            snapshot
                .bars
                .iter()
                .map(|bar| {
                    vec![
                        text(bar.date.as_str()),
                        per_share(bar.open),
                        per_share(bar.high),
                        per_share(bar.low),
                        per_share(Some(bar.close)),
                        bar.volume.map_or_else(|| text(NO_VALUE), count),
                    ]
                })
                .collect(),
        )],
        FinanceItem::RelativeTrend(props, snapshot) => {
            let header = std::iter::once(text(columns.date))
                .chain(snapshot.series.iter().map(|series| {
                    numeric(match series.role {
                        RelativeSeriesRole::Benchmark => {
                            (labels.qualified)(&series.name, labels.benchmark)
                        }
                        RelativeSeriesRole::Subject => series.name.to_string(),
                    })
                }))
                .collect();
            let rows = snapshot
                .dates
                .iter()
                .enumerate()
                .map(|(index, date)| {
                    std::iter::once(text(date.as_str()))
                        .chain(snapshot.series.iter().map(|series| {
                            text(relative_change(&series.values, index, locale).text)
                        }))
                        .collect()
                })
                .collect();
            vec![table(
                [
                    title(&props.title, components.relative_trend),
                    &(labels.change_since)(&snapshot.dates[0]),
                ]
                .join(" · "),
                header,
                rows,
            )]
        }
        FinanceItem::FinancialTrend(props, snapshot) => vec![table(
            [
                title(&props.title, components.financial_trend),
                &snapshot.currency,
            ]
            .join(" · "),
            vec![
                text(columns.period_end),
                numeric(columns.revenue),
                numeric(columns.parent_net_income),
            ],
            snapshot
                .periods
                .iter()
                .map(|period| {
                    vec![
                        text(period.period_end.as_str()),
                        amount(period.revenue),
                        amount(period.parent_net_income),
                    ]
                })
                .collect(),
        )],
        FinanceItem::Shareholding(props, snapshot) => {
            let title = title(&props.title, components.shareholding);
            let mut summary = vec![vec![
                text(labels.total_holders),
                count(snapshot.total_holders),
            ]];
            if let Some(free_float) = snapshot.free_float_percent {
                summary.push(vec![text(labels.free_float), percent(free_float)]);
            }
            vec![
                table(
                    title.to_owned(),
                    vec![
                        wide(columns.holder),
                        numeric(columns.held_percent),
                        numeric(columns.held_shares),
                    ],
                    snapshot
                        .holders
                        .iter()
                        .map(|holder| {
                            vec![
                                text(holder.name.as_str()),
                                percent(holder.held_percent),
                                count(holder.held_shares),
                            ]
                        })
                        .collect(),
                ),
                table(
                    [title, labels.summary].join(" · "),
                    vec![text(columns.item), numeric(columns.value)],
                    summary,
                ),
            ]
        }
        FinanceItem::PeerComparison(props, snapshot) => {
            let currency = snapshot
                .companies
                .first()
                .and_then(|company| company.currency.as_deref());
            let header = std::iter::once(wide(columns.company))
                .chain(snapshot.metrics.iter().map(|metric| {
                    numeric(match currency {
                        Some(currency) if in_currency(metric.kind) => {
                            (labels.qualified)(&metric.label, currency)
                        }
                        _ => metric.label.to_string(),
                    })
                }))
                .collect();
            let rows = snapshot
                .companies
                .iter()
                .map(|company| {
                    let name = format!("{} · {}", company.code, company.name);
                    let name = if company.code == snapshot.subject {
                        (labels.qualified)(&name, labels.subject)
                    } else {
                        name
                    };
                    std::iter::once(text(name))
                        .chain(snapshot.metrics.iter().map(|metric| {
                            let value = snapshot
                                .values
                                .0
                                .get(metric.id.as_str())
                                .and_then(|row| row.0.get(company.code.as_str()))
                                .copied()
                                .flatten();
                            metric_cell(metric.kind, snapshot.unit, value)
                        }))
                        .collect()
                })
                .collect();
            vec![table(
                title(&props.title, components.peer_comparison).to_owned(),
                header,
                rows,
            )]
        }
        FinanceItem::MetricTable(props, snapshot) => {
            vec![metric_table_model(props, snapshot, locale)]
        }
        FinanceItem::EventTimeline(props, snapshot) => vec![table(
            title(&props.title, components.event_timeline).to_owned(),
            vec![
                text(columns.date),
                text(columns.r#type),
                wide(columns.event),
                wide(columns.terms),
            ],
            snapshot
                .events
                .iter()
                .map(|event| {
                    vec![
                        text(event.date.as_str()),
                        text(labels.events.get(event.r#type)),
                        text(event.title.as_str()),
                        text(event.terms.as_deref().unwrap_or(NO_VALUE)),
                    ]
                })
                .collect(),
        )],
        FinanceItem::ChangeList(props, snapshot) => vec![table(
            title(&props.title, components.change_list).to_owned(),
            vec![
                text(columns.code),
                wide(columns.name),
                numeric(columns.change),
                wide(columns.note),
            ],
            snapshot
                .items
                .iter()
                .map(|entry| {
                    vec![
                        text(entry.code.as_str()),
                        text(entry.name.as_str()),
                        text(format_percent_change_in(entry.change_percent, locale.format()).text),
                        text(entry.note.as_str()),
                    ]
                })
                .collect(),
        )],
        FinanceItem::KpiStrip(props, snapshot) => {
            let title = title(&props.title, components.kpi_strip);
            vec![table(
                [Some(title), snapshot.currency.as_deref()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
                vec![
                    wide(columns.metric),
                    numeric(columns.value),
                    numeric(columns.change),
                    text(columns.versus),
                ],
                snapshot
                    .items
                    .iter()
                    .map(|kpi| {
                        vec![
                            text(kpi.label.as_str()),
                            figure_cell(kpi_figure(kpi, snapshot.unit), locale),
                            text(
                                kpi_change(kpi, snapshot.unit, locale)
                                    .map_or_else(String::new, |change| change.text),
                            ),
                            text(
                                kpi.change
                                    .as_ref()
                                    .and_then(|change| change.vs.as_deref())
                                    .unwrap_or(NO_VALUE),
                            ),
                        ]
                    })
                    .collect(),
            )]
        }
        FinanceItem::FigureChip(_, snapshot) => {
            let measure = figure_measure(snapshot);
            let change = figure_text(snapshot, locale).change;
            vec![table(
                [Some(components.figure_chip), figure_currency(snapshot)]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
                vec![
                    wide(columns.metric),
                    numeric(columns.value),
                    numeric(columns.change),
                ],
                vec![vec![
                    text(snapshot.label.as_str()),
                    figure_cell(Figure::new(measure, Some(snapshot.value)), locale),
                    text(change.map_or_else(String::new, |change| change.text)),
                ]],
            )]
        }
        FinanceItem::SectorMap(props, snapshot) => {
            let words = crate::cards::labels::sectors(locale);
            vec![table(
                [
                    title(&props.title, components.sector_map),
                    &snapshot.currency,
                ]
                .join(" · "),
                vec![
                    wide(words.sector),
                    numeric(columns.change),
                    numeric(words.net_inflow),
                ],
                snapshot
                    .sectors
                    .iter()
                    .map(|sector| {
                        vec![
                            text(sector.name.as_str()),
                            metric_cell(MetricKind::Percent, None, sector.change_percent),
                            metric_cell(MetricKind::Amount, Some(snapshot.unit), sector.net_inflow),
                        ]
                    })
                    .collect(),
            )]
        }
        FinanceItem::StatementSankey(props, snapshot) => {
            // One row per link, named by its lines' labels.
            let line = |id: &str| {
                snapshot
                    .nodes
                    .iter()
                    .find(|n| n.id == id)
                    .map_or(id, |n| n.label.as_str())
                    .to_owned()
            };
            vec![table(
                [
                    title(&props.title, components.statement_sankey),
                    &period_text(&snapshot.period, locale),
                    &snapshot.currency,
                ]
                .join(" · "),
                vec![wide(columns.item), numeric(columns.value)],
                snapshot
                    .links
                    .iter()
                    .map(|l| {
                        vec![
                            text(format!("{} → {}", line(&l.source), line(&l.target))),
                            metric_cell(MetricKind::Amount, Some(snapshot.unit), Some(l.value)),
                        ]
                    })
                    .collect(),
            )]
        }
        FinanceItem::SecuritySummary(props, snapshot) => {
            let name = security_name(&snapshot.names, locale);
            let fields = security_fields(snapshot, locale);
            vec![table(
                title(&props.title, components.security_summary).to_owned(),
                vec![wide(columns.item), text(columns.value)],
                std::iter::once((crate::cards::labels::securities(locale).name, name))
                    .chain(fields)
                    .map(|(label, value)| vec![text(label), text(value)])
                    .collect(),
            )]
        }
        FinanceItem::ValuationSensitivity(props, snapshot) => sensitivity_tables(
            title(&props.title, components.valuation_sensitivity),
            snapshot,
            locale,
        ),
    }
}

fn sensitivity_tables(
    title: &str,
    snapshot: &ValuationSensitivitySnapshot,
    locale: Locale,
) -> Vec<DataTableModel> {
    let labels = labels(locale);
    let rows = &snapshot.rows;
    let columns = &snapshot.columns;
    let header: Vec<_> = std::iter::once(wide(&(labels.at)(&rows.label, &columns.label)))
        .chain(
            columns
                .values
                .iter()
                .map(|&value| numeric(super::axis_text(columns, value, locale))),
        )
        .collect();
    let grid = |cell: &dyn Fn(Option<f64>) -> DataCell| {
        rows.values
            .iter()
            .enumerate()
            .map(|(row, &row_value)| {
                std::iter::once(figure_cell(
                    metric_figure(rows.kind.into(), None, Some(row_value)),
                    locale,
                ))
                .chain((0..columns.values.len()).map(|column| {
                    let value = snapshot
                        .values
                        .get(row)
                        .and_then(|values| values.get(column))
                        .copied()
                        .flatten();
                    let shown = cell(value);
                    if is_base_cell(snapshot, row, column) && shown.text != NO_VALUE {
                        text((labels.qualified)(&shown.text, labels.base_case))
                    } else {
                        shown
                    }
                }))
                .collect()
            })
            .collect()
    };
    let caption = [
        Some(title),
        Some(&snapshot.metric.label),
        snapshot.currency.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    let values = grid(&|value| {
        figure_cell(
            metric_figure(snapshot.metric.kind, snapshot.unit, value),
            locale,
        )
    });
    if let Some(reference) = &snapshot.reference {
        let reference_label = format!(
            "{} {}",
            reference.label,
            cell_text(snapshot, Some(reference.value), locale)
        );
        let change_title = (labels.against)(labels.columns.change, &reference_label);
        let changes = grid(&|value| {
            text(
                reference_change(value, Some(reference))
                    .expect("reference is present")
                    .text,
            )
        });
        vec![
            table(caption, header.clone(), values),
            table([title, &change_title].join(" · "), header, changes),
        ]
    } else {
        vec![table(caption, header, values)]
    }
}

/// Counts the null figures that contribute to the Host's degraded state.
#[must_use]
pub fn finance_missing_values(item: FinanceItem<'_>) -> usize {
    match item {
        FinanceItem::PriceTrend(_, snapshot) => snapshot
            .bars
            .iter()
            .map(|bar| {
                [
                    bar.open.is_none(),
                    bar.high.is_none(),
                    bar.low.is_none(),
                    bar.volume.is_none(),
                ]
                .into_iter()
                .filter(|missing| *missing)
                .count()
            })
            .sum(),
        FinanceItem::RelativeTrend(_, snapshot) => snapshot
            .series
            .iter()
            .flat_map(|series| &series.values)
            .filter(|value| value.is_none())
            .count(),
        FinanceItem::FinancialTrend(_, snapshot) => snapshot
            .periods
            .iter()
            .flat_map(|period| [period.revenue, period.parent_net_income])
            .filter(Option::is_none)
            .count(),
        _ => 0,
    }
}
