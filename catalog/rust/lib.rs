#![forbid(unsafe_code)]
//! fin-ui's finance catalog (`aimpact-inc/fin-ui/finance/v1`) for gen-ui's native renderer, without JS.
//!
//! ```
//! use fin_ui_catalog::{FinanceCatalogOptions, finance_catalog, finance_catalog_definition};
//! use gen_ui_nsh::CatalogRegistryHandle;
//!
//! let registry = CatalogRegistryHandle::with_standard();
//! registry
//!     .with_mut(|r| {
//!         let options = FinanceCatalogOptions::default();
//!         r.register_native_catalog(finance_catalog_definition(), finance_catalog(options))
//!     })
//!     .expect("the finance catalog registers");
//! // gen_ui_surface().catalog_registry_id(Some(registry.id()))
//! ```
//!
//! Each component draws its bound snapshot with fin-ui's own card: the title is model text, the subject, "Data as of"
//! and the source line come from the snapshot. The surface supplies the strings and the card's class.
//!
//! [`web_sourced_catalog`] is a catalog of its own (`aimpact-inc/fin-ui/finance-web/v1`) for figures that a model read
//! on public web pages. Its one component draws the same views, always marked as not verified.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use fin_ui::base::source_text;
pub use fin_ui::base::{Locale, PriceConvention};
use fin_ui::cards::data::{WebView, security_name, web_model};
use fin_ui::cards::spec::{
    ChangeListSnapshot, EventTimelineSnapshot, FigureChipSnapshot, FinanceProps,
    FinancialTrendSnapshot, KpiSnapshot, MetricCompareProps, MetricCompareSnapshot,
    MetricTableSnapshot, PeerComparisonSnapshot, PriceChartSnapshot, PriceTrendSnapshot,
    RelativeTrendSnapshot, SectorMapSnapshot, SecuritySummarySnapshot, ShareholdingSnapshot,
    StatementChartSnapshot, StatementSankeySnapshot, Subject, ValuationSensitivitySnapshot,
    WebSourcedSnapshot,
};
use fin_ui::cards::{
    change_list::change_list_card, event_timeline::event_timeline_card, figure_chip::figure_chip,
    kpi_strip::kpi_strip, metric_compare::metric_compare_card, metric_table::metric_table_card,
    security_summary::security_summary_card, shareholding::shareholding_card,
    valuation_sensitivity::valuation_sensitivity_card, web_sourced::web_sourced,
};
use fin_ui::charts::finance::{
    financial_trend_chart, peer_comparison_chart, price_chart, price_trend_chart,
    relative_trend_chart, statement_chart,
};
use fin_ui::charts::sector_map::sector_map_chart;
use fin_ui::charts::statement_sankey::statement_sankey_chart;
use gen_ui_nsh::{
    NativeComponentRenderer, NativeRenderContext, apply_accessibility, resolve_data_as_of,
};
use nsh_core::element::{JsValue, PropError, from_json};
use nsh_core::prelude::*;
use serde_json::Value;

static DEFINITION: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../catalog.json")).expect("catalog.json is JSON")
});

static WEB_DEFINITION: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../web-catalog.json")).expect("web-catalog.json is JSON")
});

/// The A2UI v1.0 catalog definition (`catalog/catalog.json`).
#[must_use]
pub fn finance_catalog_definition() -> &'static Value {
    &DEFINITION
}

/// What the app decides for every finance component. To change it, register the catalog with the new options in a
/// registry of its own and give the surface that registry's ID.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FinanceCatalogOptions {
    /// The language fin-ui writes figures and its own labels in.
    pub locale: Locale,
    /// Which color a rise takes; the locale's by default.
    pub convention: Option<PriceConvention>,
    /// The `https` origins whose event links may open (`https://example.com`). Any other link reads as plain text;
    /// pressed links reach the surface's `on_open_link`.
    pub allowed_origins: Vec<SharedString>,
}

/// The renderer of every component of [`finance_catalog_definition`], for
/// [`gen_ui_nsh::RustCatalogRegistry::register_native_catalog`].
#[must_use]
pub fn finance_catalog(
    options: FinanceCatalogOptions,
) -> BTreeMap<String, NativeComponentRenderer> {
    let options = Arc::new(options);
    BODIES
        .into_iter()
        .map(|(name, body)| {
            let options = Arc::clone(&options);
            let render: NativeComponentRenderer = Arc::new(move |ctx| block(ctx, body, &options));
            (name.to_owned(), render)
        })
        .collect()
}

/// The A2UI v1.0 definition of the web-sourced catalog (`catalog/web-catalog.json`).
#[must_use]
pub fn web_sourced_catalog_definition() -> &'static Value {
    &WEB_DEFINITION
}

/// The renderer of [`web_sourced_catalog_definition`]'s component. In `allowed_origins`, `*` lets every page address
/// open, for an app that opens pages in a panel of its own.
#[must_use]
pub fn web_sourced_catalog(
    options: FinanceCatalogOptions,
) -> BTreeMap<String, NativeComponentRenderer> {
    let render: NativeComponentRenderer = Arc::new(move |ctx| web_sourced_block(ctx, &options));
    BTreeMap::from([("WebSourced".to_owned(), render)])
}

/// The card of a web-sourced view. The mark, the sites and the dates are in the drawing; "Data as of" and "Source"
/// are lines of verified blocks, so the frame writes neither.
fn web_sourced_block(
    ctx: &NativeRenderContext<'_>,
    options: &FinanceCatalogOptions,
) -> Result<AnyElement, String> {
    let s: WebSourcedSnapshot = snapshot(ctx).map_err(|error| error.0)?;
    let subject = match web_model(&s, options.locale)?.view {
        WebView::KpiStrip(s) => Some(s.subject),
        WebView::StatementChart(s) => Some(s.subject),
        WebView::PeerComparison(s) => compared(&s),
        WebView::MetricTable(_) => None,
    };
    let open_link = Rc::clone(&ctx.open_link);
    let card = web_sourced()
        .snapshot(s)
        .locale(options.locale)
        .convention(options.convention)
        .allowed_origins(options.allowed_origins.clone())
        .on_open_link(move |url: &SharedString| open_link(url));
    Ok(frame(ctx, subject, card).into_element())
}

/// The company a peer comparison is of.
fn compared(s: &PeerComparisonSnapshot) -> Option<Subject> {
    let subject = s.companies.iter().find(|c| c.code == s.subject);
    subject.map(|c| Subject {
        code: c.code.clone(),
        name: c.name.clone(),
    })
}

/// What a component draws of its snapshot: whom the snapshot is about, where its data is from, and fin-ui's card.
type Body = fn(&NativeRenderContext<'_>, &FinanceCatalogOptions) -> Result<Drawn, PropError>;

struct Drawn {
    subject: Option<Subject>,
    source: Option<SharedString>,
    card: AnyElement,
    /// Whether the block draws the card frame (title, subject and as-of lines) around it.
    framed: bool,
}

impl Drawn {
    fn new(
        subject: impl Into<Option<Subject>>,
        source: Option<SharedString>,
        card: impl IntoElement,
    ) -> Result<Self, PropError> {
        Ok(Self {
            subject: subject.into(),
            source,
            card: card.into_element(),
            framed: true,
        })
    }

    /// A one-line view that carries its own as-of: no card frame, only the source line under it.
    fn frameless(source: Option<SharedString>, view: impl IntoElement) -> Result<Self, PropError> {
        Ok(Self {
            subject: None,
            source,
            card: view.into_element(),
            framed: false,
        })
    }
}

/// The bound snapshot, decoded by fin-ui's spec type.
fn snapshot<T: JsValue>(ctx: &NativeRenderContext<'_>) -> Result<T, PropError> {
    from_json(&ctx.props["snapshot"])
}

/// A display prop the model may leave out.
fn chosen<T: JsValue>(ctx: &NativeRenderContext<'_>, name: &str) -> Result<Option<T>, PropError> {
    ctx.props.get(name).map(from_json).transpose()
}

const BODIES: [(&str, Body); 17] = [
    ("MetricCompare", |ctx, o| {
        let s: MetricCompareSnapshot = snapshot(ctx)?;
        let props = MetricCompareProps {
            title: chosen(ctx, "title")?,
            size: chosen(ctx, "size")?,
            layout: chosen(ctx, "layout")?,
            metrics: from_json(&ctx.props["metrics"])?,
        };
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            metric_compare_card()
                .snapshot(s)
                .props(props)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("StatementChart", |ctx, o| {
        let s: StatementChartSnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            statement_chart()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("PriceChart", |ctx, o| {
        let s: PriceChartSnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            price_chart()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("PriceTrend", |ctx, o| {
        let s: PriceTrendSnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            price_trend_chart()
                .snapshot(s)
                .overlay(chosen(ctx, "overlay")?)
                .indicator(chosen(ctx, "indicator")?)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("RelativeTrend", |ctx, o| {
        let s: RelativeTrendSnapshot = snapshot(ctx)?;
        Drawn::new(
            None,
            s.source.clone(),
            relative_trend_chart()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("FinancialTrend", |ctx, o| {
        let s: FinancialTrendSnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            financial_trend_chart()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("Shareholding", |ctx, o| {
        let s: ShareholdingSnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            shareholding_card().snapshot(s).locale(o.locale),
        )
    }),
    ("PeerComparison", |ctx, o| {
        let s: PeerComparisonSnapshot = snapshot(ctx)?;
        Drawn::new(
            compared(&s),
            s.source.clone(),
            peer_comparison_chart()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("MetricTable", |ctx, o| {
        let s: MetricTableSnapshot = snapshot(ctx)?;
        let props = FinanceProps {
            title: chosen(ctx, "title")?,
            size: chosen(ctx, "size")?,
            layout: chosen(ctx, "layout")?,
        };
        Drawn::new(
            None,
            s.source.clone(),
            metric_table_card()
                .snapshot(s)
                .props(props)
                .locale(o.locale),
        )
    }),
    ("EventTimeline", |ctx, o| {
        let s: EventTimelineSnapshot = snapshot(ctx)?;
        let (subject, source) = (s.subject.clone(), s.source.clone());
        let card = event_timeline_card().snapshot(s).locale(o.locale);
        if o.allowed_origins.is_empty() {
            Drawn::new(subject, source, card)
        } else {
            let open_link = Rc::clone(&ctx.open_link);
            Drawn::new(
                subject,
                source,
                card.allowed_origins(o.allowed_origins.clone())
                    .on_open_link(move |url: &SharedString| open_link(url)),
            )
        }
    }),
    ("ChangeList", |ctx, o| {
        let s: ChangeListSnapshot = snapshot(ctx)?;
        Drawn::new(
            None,
            s.source.clone(),
            change_list_card()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("KpiStrip", |ctx, o| {
        let s: KpiSnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            kpi_strip()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("ValuationSensitivity", |ctx, o| {
        let s: ValuationSensitivitySnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            valuation_sensitivity_card()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("FigureChip", |ctx, o| {
        let s: FigureChipSnapshot = snapshot(ctx)?;
        Drawn::frameless(
            s.source.clone(),
            figure_chip()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
        )
    }),
    ("SecuritySummary", |ctx, o| {
        let s: SecuritySummarySnapshot = snapshot(ctx)?;
        // The frame names the security as the card does: in the catalog's language.
        let subject = Subject {
            code: s.symbol.clone(),
            name: security_name(&s.names, o.locale).to_owned().into(),
        };
        Drawn::new(
            subject,
            s.source.clone(),
            security_summary_card().snapshot(s).locale(o.locale),
        )
    }),
    ("StatementSankey", |ctx, o| {
        let s: StatementSankeySnapshot = snapshot(ctx)?;
        Drawn::new(
            s.subject.clone(),
            s.source.clone(),
            statement_sankey_chart().snapshot(s).locale(o.locale),
        )
    }),
    ("SectorMap", |ctx, o| {
        let s: SectorMapSnapshot = snapshot(ctx)?;
        // A map of many sectors is of no one security: no subject line.
        Drawn::new(
            None,
            s.source.clone(),
            sector_map_chart().snapshot(s).locale(o.locale),
        )
    }),
];

const CARD: &str = "gap-2 rounded-xl border border-border bg-card p-4";
const MUTED: &str = "text-xs text-muted-foreground";

fn line(ctx: &NativeRenderContext<'_>, name: &str, content: String, class: &'static str) -> Text {
    text(SharedString::from(content))
        .test_id(&format!("{}-{name}", ctx.test_id))
        .app_class(Some(SharedString::new_static(class)))
}

/// The card of one block. The app's `cardClass`, else its recipe's, replaces fin-ui's own surface. A frameless view
/// (the figure chip) draws without the card: it already writes its own as-of, and a title would make it a card.
/// A snapshot or prop that does not decode returns `Err` so `gen-ui-nsh` draws the surface's component fallback
/// (`render_fallback` or the default failed block) and emits a `COMPONENT_ERROR` diagnostic.
fn block(
    ctx: &NativeRenderContext<'_>,
    body: Body,
    options: &FinanceCatalogOptions,
) -> Result<AnyElement, String> {
    let drawn = body(ctx, options).map_err(|error| error.0)?;
    let source = drawn
        .source
        .map(|name| source_text(&name, options.locale).test_id(&format!("{}-source", ctx.test_id)));
    if !drawn.framed {
        let chip = view()
            .test_id(ctx.test_id)
            .app_class(Some(SharedString::new_static("items-start gap-1")))
            .child(drawn.card)
            .children(source);
        return Ok(apply_accessibility(chip, ctx.accessibility, None).into_element());
    }
    let extension = format!(
        "/components/{}/metadata/extensions/com_aimpact_genui/asOf",
        ctx.component_type
    );
    let as_of = DEFINITION
        .pointer(&extension)
        .and_then(Value::as_str)
        .and_then(|pointer| resolve_data_as_of(&ctx.props["snapshot"], pointer))
        .map(|date| line(ctx, "as-of", ctx.strings.format_data_as_of(&date), MUTED));
    Ok(frame(ctx, drawn.subject, drawn.card)
        .children(as_of)
        .children(source)
        .into_element())
}

/// The card surface with the model's title, the subject and `card`.
fn frame(ctx: &NativeRenderContext<'_>, subject: Option<Subject>, card: impl IntoElement) -> View {
    let (card_class, recipe) = (ctx.card_class, ctx.design_recipe);
    let frame = view()
        .test_id(ctx.test_id)
        .app_class(move || {
            let given = |class: &SharedString| !class.is_empty();
            let class = card_class.get().filter(given).or_else(|| {
                recipe.with(|r| r.as_ref().and_then(|r| r.card_class.clone()).filter(given))
            });
            Some(class.unwrap_or(SharedString::new_static(CARD)))
        })
        .children(ctx.props["title"].as_str().map(|title| {
            let class = "text-sm font-semibold text-ai-narrative-foreground";
            line(ctx, "title", title.to_owned(), class)
        }));
    let frame = apply_accessibility(frame, ctx.accessibility, None);
    let subject = subject.map(|s| line(ctx, "subject", format!("{} · {}", s.name, s.code), MUTED));
    frame.children(subject).child(card)
}
