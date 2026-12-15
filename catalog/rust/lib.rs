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
//! Each component draws its bound snapshot with fin-ui's own card: the title is model text, the subject and
//! "Data as of" come from the snapshot. The surface supplies the strings and the card's class.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

pub use fin_ui::base::{Locale, PriceConvention};
use fin_ui::cards::spec::{
    ChangeListSnapshot, EventTimelineSnapshot, FinanceProps, FinancialTrendSnapshot, KpiSnapshot,
    MetricCompareProps, MetricCompareSnapshot, MetricTableSnapshot, PeerComparisonSnapshot,
    PriceChartSnapshot, PriceTrendSnapshot, RelativeTrendSnapshot, ShareholdingSnapshot,
    StatementChartSnapshot, Subject, ValuationSensitivitySnapshot,
};
use fin_ui::cards::{
    change_list::change_list_card, event_timeline::event_timeline_card, kpi_strip::kpi_strip,
    metric_compare::metric_compare_card, metric_table::metric_table_card,
    shareholding::shareholding_card, valuation_sensitivity::valuation_sensitivity_card,
};
use fin_ui::charts::finance::{
    financial_trend_chart, peer_comparison_chart, price_chart, price_trend_chart,
    relative_trend_chart, statement_chart,
};
use gen_ui_nsh::{
    DiagnosticKind, NativeComponentRenderer, NativeRenderContext, SurfaceDiagnosticEvent,
    apply_accessibility, resolve_data_as_of,
};
use nsh_core::element::{JsValue, PropError, from_json};
use nsh_core::prelude::*;
use serde_json::Value;

static DEFINITION: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../catalog.json")).expect("catalog.json is JSON")
});

/// The A2UI v1.0 catalog definition (`catalog/catalog.json`).
#[must_use]
pub fn finance_catalog_definition() -> &'static Value {
    &DEFINITION
}

/// The links of events an app lets a reader open.
#[derive(Clone)]
pub struct EventLinks {
    /// The `https` origins that may open (`https://example.com`). Any other link reads as plain text.
    pub allowed_origins: Vec<SharedString>,
    /// Opens a pressed link. The app checks the URL again.
    pub open: Arc<dyn Fn(&str) + Send + Sync>,
}

/// What the app decides for every finance component. To change it, register the catalog with the new options in a
/// registry of its own and give the surface that registry's ID.
#[derive(Clone, Default)]
pub struct FinanceCatalogOptions {
    /// The language fin-ui writes figures and its own labels in.
    pub locale: Locale,
    /// Which color a rise takes; the locale's by default.
    pub convention: Option<PriceConvention>,
    /// The event links that open; none by default.
    pub links: Option<EventLinks>,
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

/// What a component draws of its snapshot: whom the snapshot is about, and fin-ui's card.
type Body = fn(&NativeRenderContext<'_>, &FinanceCatalogOptions) -> Result<Drawn, PropError>;

struct Drawn {
    subject: Option<Subject>,
    card: AnyElement,
}

impl Drawn {
    fn new(subject: impl Into<Option<Subject>>, card: impl IntoElement) -> Result<Self, PropError> {
        Ok(Self {
            subject: subject.into(),
            card: card.into_element(),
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

const BODIES: [(&str, Body); 13] = [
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
            shareholding_card().snapshot(s).locale(o.locale),
        )
    }),
    ("PeerComparison", |ctx, o| {
        let s: PeerComparisonSnapshot = snapshot(ctx)?;
        let subject = s.companies.iter().find(|c| c.code == s.subject);
        Drawn::new(
            subject.map(|c| Subject {
                code: c.code.clone(),
                name: c.name.clone(),
            }),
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
            metric_table_card()
                .snapshot(s)
                .props(props)
                .locale(o.locale),
        )
    }),
    ("EventTimeline", |ctx, o| {
        let s: EventTimelineSnapshot = snapshot(ctx)?;
        let subject = s.subject.clone();
        let card = event_timeline_card().snapshot(s).locale(o.locale);
        match o.links.clone() {
            None => Drawn::new(subject, card),
            Some(EventLinks {
                allowed_origins,
                open,
            }) => Drawn::new(
                subject,
                card.allowed_origins(allowed_origins)
                    .on_open_link(move |url: &SharedString| open(url)),
            ),
        }
    }),
    ("ChangeList", |ctx, o| {
        let s: ChangeListSnapshot = snapshot(ctx)?;
        Drawn::new(
            None,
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
            valuation_sensitivity_card()
                .snapshot(s)
                .locale(o.locale)
                .convention(o.convention),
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

/// The card of one block. The app's `cardClass`, else its recipe's, replaces fin-ui's own surface.
fn block(ctx: &NativeRenderContext<'_>, body: Body, options: &FinanceCatalogOptions) -> AnyElement {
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
    let drawn = match body(ctx, options) {
        Ok(drawn) => drawn,
        Err(error) => {
            (ctx.emit_diagnostic)(SurfaceDiagnosticEvent {
                kind: DiagnosticKind::A2uiError,
                surface_id: Some(ctx.surface_id.to_owned().into()),
                component_id: Some(ctx.component_id.to_owned().into()),
                component_type: Some(ctx.component_type.to_owned().into()),
                code: Some(SharedString::new_static("snapshot_invalid")),
                message: Some(error.0.into()),
                ..SurfaceDiagnosticEvent::default()
            });
            // A panic would reach the surface's fallback slot, but it ends the page on the web (`panic = "abort"`).
            let failed = format!("⚠ {}", ctx.strings.block_failed);
            return frame
                .child(line(ctx, "failed", failed, MUTED))
                .into_element();
        }
    };
    let subject = drawn
        .subject
        .map(|s| line(ctx, "subject", format!("{} · {}", s.name, s.code), MUTED));
    let extension = format!(
        "/components/{}/metadata/extensions/com_aimpact_genui/asOf",
        ctx.component_type
    );
    let as_of = DEFINITION
        .pointer(&extension)
        .and_then(Value::as_str)
        .and_then(|pointer| resolve_data_as_of(&ctx.props["snapshot"], pointer))
        .map(|date| line(ctx, "as-of", ctx.strings.format_data_as_of(&date), MUTED));
    frame
        .children(subject)
        .child(drawn.card)
        .children(as_of)
        .into_element()
}
