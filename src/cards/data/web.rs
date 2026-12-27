//! Figures a model read on public web pages, as every surface draws them: the view, the mark, and what the page
//! prints for each figure. The screen, the static drawing and the Data tables all read [`web_model`].

use nsh_core::prelude::SharedString;

use super::tables::{
    DataCell, DataTableModel, FinanceItem, finance_tables, numeric, table, text, title, wide,
};
use super::{kpi_change, kpi_figure, metric_figure, period_label};
use crate::base::Locale;
use crate::cards::labels::{WebLabels, labels, web};
use crate::cards::spec::{
    ChangeKind, FinanceProps, KpiSnapshot, MetricKind, MetricTableSnapshot, PeerComparisonSnapshot,
    StatementChartSnapshot, Unit, WebSign, WebSource, WebSourcedSnapshot, pointer_of,
};
use crate::core::format::{Figure, figure_value, format_figure};

/// The one view a [`WebSourcedSnapshot`] wraps, each label followed by the page's own name where the two differ.
#[derive(Debug, Clone, PartialEq)]
pub enum WebView {
    /// Headline figures.
    KpiStrip(KpiSnapshot),
    /// Company metric table.
    MetricTable(MetricTableSnapshot),
    /// Statement chart.
    StatementChart(StatementChartSnapshot),
    /// Peer comparison.
    PeerComparison(PeerComparisonSnapshot),
}

impl WebView {
    /// The view as the finance item that draws it.
    #[must_use]
    pub fn item<'a>(&'a self, props: &'a FinanceProps) -> FinanceItem<'a> {
        match self {
            Self::KpiStrip(s) => FinanceItem::KpiStrip(props, s),
            Self::MetricTable(s) => FinanceItem::MetricTable(props, s),
            Self::StatementChart(s) => FinanceItem::StatementChart(props, s),
            Self::PeerComparison(s) => FinanceItem::PeerComparison(props, s),
        }
    }

    /// The date of the view's data.
    #[must_use]
    pub fn as_of(&self) -> &str {
        match self {
            Self::KpiStrip(s) => &s.as_of,
            Self::MetricTable(s) => &s.as_of,
            Self::StatementChart(s) => &s.as_of,
            Self::PeerComparison(s) => &s.as_of,
        }
    }

    /// The view's localized component name.
    #[must_use]
    pub fn name(&self, locale: Locale) -> &'static str {
        let names = &labels(locale).components;
        match self {
            Self::KpiStrip(_) => names.kpi_strip,
            Self::MetricTable(_) => names.metric_table,
            Self::StatementChart(_) => names.statement_chart,
            Self::PeerComparison(_) => names.peer_comparison,
        }
    }
}

/// Words of a page and the page they are from, an index into [`WebModel::sources`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebQuoteText {
    /// The words, as the page has them.
    pub text: String,
    /// The page.
    pub source: usize,
}

/// One figure of the view beside what the page prints for it.
#[derive(Debug, Clone, PartialEq)]
pub struct WebFigureModel {
    /// Pointer from the snapshot to the figure.
    pub pointer: String,
    /// The view's own label of the figure's row.
    pub label: String,
    /// What the figure is: its label, and its period or company.
    pub name: String,
    /// The row's name on the page.
    pub row: String,
    /// The page's sign, digits and scale: `32.47 cents`.
    pub printed: String,
    /// The figure as the view draws it, with its currency: `CNY 0.3247`.
    pub drawn: String,
    /// The unscaled number.
    pub value: Option<f64>,
    /// The date of the figure's data.
    pub date: String,
    /// The quote of the digits, then those of the scale, currency and date where they differ.
    pub quotes: Vec<WebQuoteText>,
}

/// A page the figures are from, in the order the snapshot numbers them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSourceModel {
    /// The site's name.
    pub site: String,
    /// The page's title.
    pub title: String,
    /// The page's address.
    pub url: String,
    /// When the page says it was published.
    pub published: Option<String>,
    /// When the Host read the page.
    pub captured: String,
}

/// A web-sourced view in the texts every surface writes.
#[derive(Debug, Clone, PartialEq)]
pub struct WebModel {
    /// The view.
    pub view: WebView,
    /// The words that say the figures are not verified.
    pub mark: &'static str,
    /// The sites, the data date and the capture date, each its own text.
    pub facts: Vec<String>,
    /// Every figure, in the view's order.
    pub figures: Vec<WebFigureModel>,
    /// The pages.
    pub sources: Vec<WebSourceModel>,
}

impl WebModel {
    /// The page's names of the rows that the view names differently, in full: a label beside a bar may be cut.
    #[must_use]
    pub fn row_names(&self, locale: Locale) -> Option<String> {
        let mut rows: Vec<String> = Vec::new();
        for f in &self.figures {
            let row = format!("{} — {}", f.label, f.row);
            if f.label.trim() != f.row.trim() && !rows.contains(&row) {
                rows.push(row);
            }
        }
        (!rows.is_empty()).then(|| (labels(locale).labelled)(web(locale).row, &rows.join("; ")))
    }
}

impl WebFigureModel {
    /// What the page prints, then what the view draws where the two differ: `32.47 cents → CNY 0.3247`.
    #[must_use]
    pub fn wording(&self) -> String {
        if self.printed == self.drawn {
            self.drawn.clone()
        } else {
            format!("{} → {}", self.printed, self.drawn)
        }
    }

    /// The page of the figure's digits, an index into [`WebModel::sources`]: the first quote is theirs.
    #[must_use]
    pub fn source(&self) -> usize {
        self.quotes[0].source
    }
}

/// Collects the figures of a view, refusing one the snapshot gives no page wording or quote for.
struct Reader<'a> {
    snapshot: &'a WebSourcedSnapshot,
    locale: Locale,
    words: &'static WebLabels,
    figures: Vec<WebFigureModel>,
}

/// What a figure is written as, beside its digits.
struct Shown {
    label: SharedString,
    name: String,
    drawn: String,
    value: Option<f64>,
    date: SharedString,
    suffix: &'static str,
}

impl Reader<'_> {
    fn quote(&self, id: &str) -> Result<WebQuoteText, String> {
        let quote = self.snapshot.quotes.iter().find(|q| q.id.as_str() == id);
        let quote = quote.ok_or_else(|| format!("no quote {id:?}"))?;
        let source = |s: &WebSource| s.id == quote.source_id;
        Ok(WebQuoteText {
            text: quote.text.to_string(),
            source: self
                .snapshot
                .sources
                .iter()
                .position(source)
                .ok_or_else(|| format!("no source {:?}", quote.source_id.as_str()))?,
        })
    }

    /// Reads the figure at `path` and returns the page's name for it; `cited` are the pointers of the date and
    /// currency it depends on.
    fn figure(
        &mut self,
        path: &[&str],
        cited: &[String],
        shown: Shown,
    ) -> Result<SharedString, String> {
        let pointer = pointer_of(path);
        let snapshot = self.snapshot;
        let page = snapshot.figures.0.get(&pointer);
        let page = page.ok_or_else(|| format!("no page wording for {pointer}"))?;
        let mut ids = vec![page.cite.as_str(), page.scale.cite.as_str()];
        for pointer in cited {
            let given = snapshot.citations.0.get(pointer).filter(|g| !g.is_empty());
            let given = given.ok_or_else(|| format!("no quote for {pointer}"))?;
            ids.extend(given.iter().map(SharedString::as_str));
        }
        let mut quotes: Vec<WebQuoteText> = Vec::new();
        for id in ids {
            let quote = self.quote(id)?;
            if !quotes.contains(&quote) {
                quotes.push(quote);
            }
        }
        let sign = match page.sign {
            WebSign::Positive => "",
            WebSign::Negative => "−",
        };
        let scale = self.words.scale(page.scale.value);
        self.figures.push(WebFigureModel {
            pointer,
            label: shown.label.to_string(),
            name: shown.name,
            row: page.row.to_string(),
            printed: format!("{sign}{}{scale}{}", page.digits.as_str(), shown.suffix),
            drawn: shown.drawn,
            value: shown.value,
            date: Locale::date(&shown.date),
            quotes,
        });
        Ok(page.row.clone())
    }

    /// `label`, followed by the page's names for it where they differ.
    fn label(&self, label: &SharedString, rows: &[SharedString]) -> SharedString {
        let mut names: Vec<&str> = Vec::new();
        for row in rows.iter().map(|row| row.trim()) {
            if row != label.trim() && !names.contains(&row) {
                names.push(row);
            }
        }
        if names.is_empty() {
            return label.clone();
        }
        (labels(self.locale).qualified)(label, &names.join(" / ")).into()
    }

    fn written(&self, figure: Figure, kind: MetricKind, currency: Option<&SharedString>) -> String {
        let text = format_figure(figure, self.locale.format());
        match currency.filter(|_| in_currency(kind)) {
            Some(currency) => format!("{} {text}", currency.as_str()),
            None => text,
        }
    }
}

const fn in_currency(kind: MetricKind) -> bool {
    matches!(kind, MetricKind::Amount | MetricKind::PerShare)
}

const fn suffix(kind: MetricKind) -> &'static str {
    match kind {
        MetricKind::Percent => "%",
        _ => "",
    }
}

/// `unit`, which an amount among `kinds` needs.
fn unit_for(
    mut kinds: impl Iterator<Item = MetricKind>,
    unit: Option<Unit>,
) -> Result<Option<Unit>, String> {
    if unit.is_none() && kinds.any(|kind| kind == MetricKind::Amount) {
        return Err("amount figures need a unit".into());
    }
    Ok(unit)
}

/// The pointers of a figure's date and, for money, of `currency`, which it needs.
fn cited(
    date: String,
    kind: MetricKind,
    currency: Option<&SharedString>,
    pointer: String,
) -> Result<Vec<String>, String> {
    if !in_currency(kind) {
        return Ok(vec![date]);
    }
    if currency.is_none() {
        return Err(format!("no currency at {pointer}"));
    }
    Ok(vec![date, pointer])
}

/// The texts of a web-sourced snapshot.
///
/// # Errors
///
/// The snapshot does not hold exactly one view, the view carries a data tool's own source or reasons, or a figure has
/// no page wording, quote or, for money, currency. Such a figure must not be drawn: the reader could not tell what stands behind it.
pub fn web_model(snapshot: &WebSourcedSnapshot, locale: Locale) -> Result<WebModel, String> {
    let words = web(locale);
    let mut reader = Reader {
        snapshot,
        locale,
        words,
        figures: Vec::new(),
    };
    let view = match (
        &snapshot.kpi_strip,
        &snapshot.metric_table,
        &snapshot.statement_chart,
        &snapshot.peer_comparison,
    ) {
        (Some(s), None, None, None) => {
            from_no_tool(&s.source, s.missing_reasons.is_some())?;
            WebView::KpiStrip(kpi_strip(&mut reader, s)?)
        }
        (None, Some(s), None, None) => {
            from_no_tool(&s.source, s.missing_reasons.is_some())?;
            WebView::MetricTable(metric_table(&mut reader, s)?)
        }
        (None, None, Some(s), None) => {
            from_no_tool(&s.source, false)?;
            WebView::StatementChart(statement_chart(&mut reader, s)?)
        }
        (None, None, None, Some(s)) => {
            from_no_tool(&s.source, false)?;
            WebView::PeerComparison(peer_comparison(&mut reader, s)?)
        }
        _ => return Err("a web-sourced snapshot holds exactly one view".into()),
    };
    if reader.figures.is_empty() {
        return Err("a web-sourced view needs a figure".into());
    }
    let figures = reader.figures;
    let facts = facts(snapshot, locale, view.as_of());
    Ok(WebModel {
        view,
        mark: words.mark,
        facts,
        figures,
        sources: snapshot
            .sources
            .iter()
            .map(|s| WebSourceModel {
                site: s.site.to_string(),
                title: s.title.to_string(),
                url: s.url.to_string(),
                published: s.published_at.as_deref().map(Locale::date),
                captured: Locale::date(&s.captured_at),
            })
            .collect(),
    })
}

fn from_no_tool(source: &Option<SharedString>, reasons: bool) -> Result<(), String> {
    if source.is_some() || reasons {
        return Err("a web-sourced view has no data tool to name or to give reasons".into());
    }
    Ok(())
}

/// The sites, the data date and the capture date (its first and last day when the pages were read on several).
fn facts(snapshot: &WebSourcedSnapshot, locale: Locale, as_of: &str) -> Vec<String> {
    let words = web(locale);
    let mut sites: Vec<&str> = Vec::new();
    for source in &snapshot.sources {
        if !sites.contains(&source.site.as_str()) {
            sites.push(&source.site);
        }
    }
    let mut days: Vec<&str> = snapshot
        .sources
        .iter()
        .map(|s| s.captured_at.split('T').next().unwrap_or_default())
        .collect();
    days.sort_unstable();
    let captured = match (days.first(), days.last()) {
        (Some(first), Some(last)) if first != last => format!("{first} – {last}"),
        (Some(day), _) => (*day).to_owned(),
        _ => String::new(),
    };
    vec![
        sites.join(words.separator),
        locale.as_of(as_of),
        (words.captured_on)(&captured),
    ]
}

fn kpi_strip(reader: &mut Reader<'_>, s: &KpiSnapshot) -> Result<KpiSnapshot, String> {
    let unit = unit_for(s.items.iter().map(|k| k.kind), s.unit)?;
    let cites = |kind| {
        let pointer = "/kpiStrip/currency".into();
        cited("/kpiStrip/asOf".into(), kind, s.currency.as_ref(), pointer)
    };
    let mut view = s.clone();
    for (i, (kpi, drawn)) in s.items.iter().zip(&mut view.items).enumerate() {
        let index = i.to_string();
        if kpi.value.is_some() {
            let figure = kpi_figure(kpi, unit);
            let shown = Shown {
                label: kpi.label.clone(),
                name: kpi.label.to_string(),
                drawn: reader.written(figure, kpi.kind, s.currency.as_ref()),
                value: figure_value(figure),
                date: s.as_of.clone(),
                suffix: suffix(kpi.kind),
            };
            let path = ["kpiStrip", "items", &index, "value"];
            let row = reader.figure(&path, &cites(kpi.kind)?, shown)?;
            drawn.label = reader.label(&kpi.label, &[row]);
        }
        if let Some(change) = kpi.change.as_ref().filter(|c| c.value.is_some()) {
            let (kind, suffix) = match change.unit {
                ChangeKind::Abs => (kpi.kind, suffix(kpi.kind)),
                ChangeKind::Percent => (MetricKind::Percent, "%"),
                ChangeKind::Pp => (MetricKind::Percent, "pp"),
            };
            let shown = Shown {
                label: kpi.label.clone(),
                name: format!(
                    "{} · {}",
                    kpi.label.as_str(),
                    labels(reader.locale).columns.change
                ),
                drawn: kpi_change(kpi, unit, reader.locale).map_or_else(String::new, |d| d.text),
                value: figure_value(metric_figure(kind, unit, change.value)),
                date: s.as_of.clone(),
                suffix,
            };
            let path = ["kpiStrip", "items", &index, "change", "value"];
            reader.figure(&path, &cites(kind)?, shown)?;
        }
    }
    Ok(view)
}

fn metric_table(
    reader: &mut Reader<'_>,
    s: &MetricTableSnapshot,
) -> Result<MetricTableSnapshot, String> {
    let unit = unit_for(s.metrics.iter().map(|m| m.kind), s.unit)?;
    let mut view = s.clone();
    for (metric, drawn) in s.metrics.iter().zip(&mut view.metrics) {
        let mut rows = Vec::new();
        for (c, company) in s.companies.iter().enumerate() {
            let cells = s.cells.0.get(metric.id.as_str());
            let cell = cells.and_then(|row| row.0.get(company.code.as_str())?.as_ref());
            let Some(cell) = cell else { continue };
            let figure = metric_figure(metric.kind, unit, Some(cell.value));
            let shown = Shown {
                label: metric.label.clone(),
                name: format!("{} · {}", metric.label.as_str(), company.name.as_str()),
                drawn: reader.written(figure, metric.kind, company.currency.as_ref()),
                value: figure_value(figure),
                date: cell.as_of.clone(),
                suffix: suffix(metric.kind),
            };
            let cites = cited(
                pointer_of(&["metricTable", "cells", &metric.id, &company.code, "asOf"]),
                metric.kind,
                company.currency.as_ref(),
                format!("/metricTable/companies/{c}/currency"),
            )?;
            let path = ["metricTable", "cells", &metric.id, &company.code, "value"];
            rows.push(reader.figure(&path, &cites, shown)?);
        }
        drawn.label = reader.label(&metric.label, &rows);
    }
    Ok(view)
}

fn statement_chart(
    reader: &mut Reader<'_>,
    s: &StatementChartSnapshot,
) -> Result<StatementChartSnapshot, String> {
    let mut view = s.clone();
    for (metric, drawn) in s.metrics.iter().zip(&mut view.metrics) {
        let mut rows = Vec::new();
        for (p, period) in s.periods.iter().enumerate() {
            let value = period.metrics.0.get(metric.id.as_str()).copied().flatten();
            if value.is_none() {
                continue;
            }
            let figure = metric_figure(MetricKind::Amount, Some(s.unit), value);
            let index = p.to_string();
            let shown = Shown {
                label: metric.label.clone(),
                name: format!(
                    "{} · {}",
                    metric.label.as_str(),
                    period_label(period.period_type, &period.period_end, reader.locale)
                ),
                drawn: reader.written(figure, MetricKind::Amount, Some(&s.currency)),
                value: figure_value(figure),
                date: period.period_end.clone(),
                suffix: "",
            };
            let cites = cited(
                format!("/statementChart/periods/{p}/periodEnd"),
                MetricKind::Amount,
                Some(&s.currency),
                "/statementChart/currency".into(),
            )?;
            let path = ["statementChart", "periods", &index, "metrics", &metric.id];
            rows.push(reader.figure(&path, &cites, shown)?);
        }
        drawn.label = reader.label(&metric.label, &rows);
    }
    Ok(view)
}

fn peer_comparison(
    reader: &mut Reader<'_>,
    s: &PeerComparisonSnapshot,
) -> Result<PeerComparisonSnapshot, String> {
    let unit = unit_for(s.metrics.iter().map(|m| m.kind), s.unit)?;
    let mut view = s.clone();
    for (metric, drawn) in s.metrics.iter().zip(&mut view.metrics) {
        let mut rows = Vec::new();
        for (c, company) in s.companies.iter().enumerate() {
            let values = s.values.0.get(metric.id.as_str());
            let value = values.and_then(|row| row.0.get(company.code.as_str()).copied().flatten());
            if value.is_none() {
                continue;
            }
            let figure = metric_figure(metric.kind, unit, value);
            let shown = Shown {
                label: metric.label.clone(),
                name: format!("{} · {}", metric.label.as_str(), company.name.as_str()),
                drawn: reader.written(figure, metric.kind, company.currency.as_ref()),
                value: figure_value(figure),
                date: s.as_of.clone(),
                suffix: suffix(metric.kind),
            };
            let cites = cited(
                "/peerComparison/asOf".into(),
                metric.kind,
                company.currency.as_ref(),
                format!("/peerComparison/companies/{c}/currency"),
            )?;
            let path = ["peerComparison", "values", &metric.id, &company.code];
            rows.push(reader.figure(&path, &cites, shown)?);
        }
        drawn.label = reader.label(&metric.label, &rows);
    }
    Ok(view)
}

/// The Data tables of a web-sourced view: the view's own, then what the page prints for each figure, then the
/// numbered pages. Every title starts with the mark, and each row of figures carries it. The second table has the
/// status, quote, address, data date and capture time of each figure as columns, so CSV and Markdown keep them.
///
/// # Errors
///
/// As [`web_model`].
pub fn web_sourced_tables(
    snapshot: &WebSourcedSnapshot,
    props: &FinanceProps,
    locale: Locale,
) -> Result<Vec<DataTableModel>, String> {
    let model = web_model(snapshot, locale)?;
    let words = web(locale);
    let columns = &labels(locale).columns;
    let marked = |title: &str| format!("{} · {title}", model.mark);
    let mut tables = finance_tables(model.view.item(props), locale);
    let own = title(&props.title, model.view.name(locale)).to_owned();
    for table in &mut tables {
        table.title = marked(&table.title);
        // On each row too: a file or a copy of the rows may leave the title out.
        table.header.push(text(words.status));
        for row in &mut table.rows {
            row.push(text(model.mark));
        }
    }
    let figures = model
        .figures
        .iter()
        .map(|f| {
            let source = &model.sources[f.source()];
            let quotes: Vec<&str> = f.quotes.iter().map(|q| q.text.as_str()).collect();
            vec![
                text(f.name.as_str()),
                DataCell {
                    value: f.value,
                    ..text(f.drawn.as_str())
                },
                text(f.printed.as_str()),
                text(f.row.as_str()),
                text(model.mark),
                text(f.date.as_str()),
                text(source.captured.as_str()),
                text(quotes.join(" / ")),
                text(source.site.as_str()),
                text(source.url.as_str()),
            ]
        })
        .collect();
    tables.push(table(
        marked(&format!("{own} · {}", words.quotes)),
        vec![
            wide(columns.metric),
            numeric(columns.value),
            numeric(words.printed),
            text(words.row),
            text(words.status),
            text(words.data_date),
            text(words.captured),
            wide(words.quote),
            text(words.site),
            wide(words.address),
        ],
        figures,
    ));
    let pages = model
        .sources
        .iter()
        .enumerate()
        .map(|(i, s)| {
            vec![
                text((i + 1).to_string()),
                text(s.site.as_str()),
                text(s.title.as_str()),
                text(s.published.as_deref().unwrap_or_default()),
                text(s.captured.as_str()),
                text(s.url.as_str()),
            ]
        })
        .collect();
    tables.push(table(
        marked(&format!("{own} · {}", words.sources)),
        vec![
            text("#"),
            text(words.site),
            wide(words.page),
            text(words.published),
            text(words.captured),
            wide(words.address),
        ],
        pages,
    ));
    Ok(tables)
}
