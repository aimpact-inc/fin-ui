#![cfg(not(target_arch = "wasm32"))]
//! The finance catalog through gen-ui's native surface, in a headless NSH app without QuickJS.

use std::sync::{Arc, Mutex};

use fin_ui_catalog::{
    FinanceCatalogOptions, Locale, PriceConvention, finance_catalog, finance_catalog_definition,
    web_sourced_catalog, web_sourced_catalog_definition,
};
use gen_ui_nsh::{
    CatalogRegistryHandle, ComponentFallbackProps, DiagnosticKind, SurfaceDiagnosticEvent,
    SurfaceOpenLinkEvent, gen_ui_surface,
};
use nsh_base::button;
use nsh_core::element::EngineContext;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};
use serde_json::{Map, Value, json};

const ORIGIN: &str = "https://www.hkexnews.hk";

/// The gallery's sample widgets, one per component: catalog component name, display props and snapshot.
fn samples() -> Vec<(String, Map<String, Value>, Value)> {
    let source = include_str!("../../../examples/gallery/fixtures.ts");
    let json = source.split_once("= ").expect("an assignment").1;
    let fixtures: Map<String, Value> =
        serde_json::from_str(json.trim().trim_end_matches(';')).expect("fixtures are JSON");
    fixtures
        .into_iter()
        .map(|(_, sample)| {
            let component = sample["component"].as_str().expect("a component");
            let name = component
                .split('_')
                .map(|word| word[..1].to_uppercase() + &word[1..])
                .collect();
            let props = sample["props"].as_object().cloned().unwrap_or_default();
            (name, props, sample["snapshot"].clone())
        })
        .collect()
}

/// A surface with one block per sample, its ID the component's name.
fn surface(samples: &[(String, Map<String, Value>, Value)]) -> Value {
    let names: Vec<&String> = samples.iter().map(|(name, ..)| name).collect();
    let mut components = vec![json!({ "id": "root", "component": "Column", "children": names })];
    let mut bindings = Map::new();
    for (name, props, snapshot) in samples {
        let mut block = props.clone();
        block.insert("id".into(), json!(name));
        block.insert("component".into(), json!(name));
        block.insert("@catalogId".into(), json!("aimpact-inc/fin-ui/finance/v1"));
        block.insert("title".into(), json!(format!("{name} title")));
        block.insert(
            "snapshot".into(),
            json!({ "@path": format!("/bindings/{name}") }),
        );
        components.push(Value::Object(block));
        bindings.insert(name.clone(), snapshot.clone());
    }
    json!({
        "version": "1.0",
        "createSurface": {
            "surfaceId": "finance.r1",
            "catalogId": "aimpact-inc/gen-ui/standard/v1",
            "components": components,
            "dataModel": { "bindings": bindings, "status": {}, "ui": {} },
        }
    })
}

#[derive(Clone)]
struct Harness {
    surface: Value,
    english: CatalogRegistryHandle,
    chinese: CatalogRegistryHandle,
    diagnostics: Arc<Mutex<Vec<SurfaceDiagnosticEvent>>>,
    opened: Arc<Mutex<Vec<SurfaceOpenLinkEvent>>>,
}

impl Harness {
    fn new(surface: Value) -> Self {
        let registry = |locale, convention| {
            let options = FinanceCatalogOptions {
                locale,
                convention,
                allowed_origins: vec![ORIGIN.into()],
            };
            let handle = CatalogRegistryHandle::with_standard();
            handle
                .with_mut(|r| {
                    r.register_native_catalog(
                        finance_catalog_definition(),
                        finance_catalog(options),
                    )
                })
                .expect("every component of catalog.json has a renderer");
            handle
        };
        Self {
            surface,
            english: registry(Locale::En, None),
            chinese: registry(Locale::ZhHans, Some(PriceConvention::GreenUp)),
            diagnostics: Arc::default(),
            opened: Arc::default(),
        }
    }

    fn start(&self) -> Headless {
        let config = EngineConfig {
            viewport: Size::new(Points(1000.0), Points(9000.0)),
            context: EngineContext::default().with(self.clone()),
            ..EngineConfig::new(windowed_root::<App>())
        };
        Headless::start(config).expect("the headless engine starts")
    }
}

struct App;

impl Component for App {
    type Props = ();
    type Event = NoEvent;

    fn view(_: (), _cx: Scope<NoEvent>) -> impl IntoElement {
        let harness = engine_context::<Harness>().expect("a harness");
        let (english, chinese) = (harness.english.id(), harness.chinese.id());
        let diagnostics = Arc::clone(&harness.diagnostics);
        let opened = Arc::clone(&harness.opened);
        let (in_chinese, own_class) = (signal(false), signal(false));
        view()
            .child(
                button()
                    .test_id("chinese")
                    .on_press(move || in_chinese.set(true))
                    .child(text("in_chinese")),
            )
            .child(
                button()
                    .test_id("class")
                    .on_press(move || own_class.set(true))
                    .child(text("own_class")),
            )
            .child(
                gen_ui_surface()
                    .bot_id("bot")
                    .item_key("finance")
                    .surface(Some(harness.surface.clone()))
                    .catalog_registry_id(move || {
                        Some(if in_chinese.get() {
                            chinese.clone()
                        } else {
                            english.clone()
                        })
                    })
                    .card_class(move || own_class.get().then(|| "p-[33px]".into()))
                    .render_fallback(|fb: &ComponentFallbackProps| {
                        text(SharedString::from(format!(
                            "{}: {}",
                            fb.component_type, fb.error
                        )))
                        .test_id(&format!("fallback-{}", fb.test_id))
                    })
                    .on_open_link(move |ev: &SurfaceOpenLinkEvent| {
                        opened.lock().expect("opened").push(ev.clone())
                    })
                    .on_diagnostic(move |d: &SurfaceDiagnosticEvent| {
                        diagnostics.lock().expect("diagnostics").push(d.clone())
                    }),
            )
    }
}

fn block(name: &str) -> String {
    format!("id:a2ui-finance-{name}")
}

#[test]
fn draws_every_component_of_the_catalog_and_follows_locale_and_card_class() {
    let samples = samples();
    let harness = Harness::new(surface(&samples));
    let mut app = harness.start();
    app.wait_for(&block("ValuationSensitivity"))
        .expect("the surface is drawn");

    let shows =
        |app: &Headless, selector: String| app.screen().matches(&selector).expect("a selector");
    let declared = finance_catalog_definition()["components"]
        .as_object()
        .expect("components");
    for name in declared.keys() {
        let (_, _, snapshot) = samples
            .iter()
            .find(|(n, ..)| n == name)
            .unwrap_or_else(|| panic!("no sample of {name}"));
        let block = block(name);
        // The figure chip is one line with its own date: no card frame, so no title, subject or "Data as of".
        let framed = name != "FigureChip";
        assert_eq!(
            shows(&app, format!("{block} >> text:{name} title")),
            framed,
            "{name}"
        );
        let as_of = snapshot["asOf"].as_str().expect("a date");
        let caption = if framed {
            format!("{block} >> text:Data as of {as_of}")
        } else {
            format!("{block} >> text:{as_of}")
        };
        assert!(shows(&app, caption), "{name}");
        // The source line follows the snapshot: drawn when it names a source, absent otherwise.
        let source = snapshot["source"].as_str().map(|s| format!("Source: {s}"));
        assert_eq!(
            shows(&app, format!("{block}-source")),
            source.is_some(),
            "{name}"
        );
        if let Some(source) = source {
            assert!(shows(&app, format!("{block} >> text:{source}")), "{name}");
        }
        // A peer comparison names its subject by code among its companies.
        let subject = snapshot["companies"]
            .as_array()
            .and_then(|all| all.iter().find(|c| c["code"] == snapshot["subject"]))
            .unwrap_or(&snapshot["subject"]);
        if let (Some(name), Some(code)) = (subject["name"].as_str(), subject["code"].as_str()) {
            let caption = format!("{block} >> text:{name} · {code}");
            assert_eq!(shows(&app, caption), framed, "{block}");
        }
    }
    assert_eq!(*harness.diagnostics.lock().expect("diagnostics"), []);
    // A security profile's frame names the security as its card does, in the catalog's language.
    let profile = |text: &str| format!("{} >> text:{text}", block("SecuritySummary"));
    assert!(shows(&app, profile("Harbour Lighthouse Holdings · HBLH")));

    app.press("text:Announcement on HKEXnews")
        .expect("press an event's link");
    {
        let opened = harness.opened.lock().expect("opened");
        let urls: Vec<_> = opened
            .iter()
            .map(|ev| (ev.component_id.as_str(), ev.url.as_str()))
            .collect();
        assert_eq!(
            urls,
            [("EventTimeline", format!("{ORIGIN}/index.htm").as_str())]
        );
    }

    let event = |label: &str| format!("{} >> text:{label}", block("EventTimeline"));
    assert!(shows(&app, event("Dividend")));
    app.press("id:chinese").expect("switch the catalog");
    app.wait_for(&event("派息")).expect("the cards are Chinese");
    assert!(!shows(&app, event("Dividend")));
    assert!(shows(&app, profile("港湾灯塔控股 · HBLH")));

    let inset = |app: &Headless| {
        let left = |selector: &str| {
            let layout = app.screen().layout(selector).expect("a selector");
            layout.expect("on screen").bounds.origin.x
        };
        left(&format!("{}-title", block("KpiStrip"))) - left(&block("KpiStrip"))
    };
    assert_ne!(inset(&app), Points(33.0));
    app.press("id:class").expect("give a card class");
    assert_eq!(inset(&app), Points(33.0));
}

#[test]
fn a_snapshot_that_does_not_decode_fails_its_own_block_only() {
    let mut samples = samples();
    for (name, _, snapshot) in &mut samples {
        if name == "KpiStrip" {
            snapshot["items"] = json!("not a list");
        }
    }
    let harness = Harness::new(surface(&samples));
    let mut app = harness.start();
    let fallback = "id:fallback-a2ui-finance-KpiStrip";
    app.wait_for(fallback)
        .expect("the surface draws its component fallback");
    assert_eq!(
        app.screen()
            .texts()
            .iter()
            .filter(|t| t.starts_with("KpiStrip: "))
            .count(),
        1
    );
    assert_eq!(app.screen().count(fallback), Ok(1));
    assert!(
        !app.screen()
            .matches(&block("KpiStrip"))
            .expect("a selector")
    );
    assert!(
        app.screen()
            .matches(&block("ValuationSensitivity"))
            .expect("a selector")
    );

    let diagnostics = harness.diagnostics.lock().expect("diagnostics");
    let reported: Vec<_> = diagnostics
        .iter()
        .map(|d| {
            (
                d.kind,
                d.component_id.as_deref(),
                d.component_type.as_deref(),
                d.code.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        reported,
        [(
            DiagnosticKind::A2uiError,
            Some("KpiStrip"),
            Some("KpiStrip"),
            Some("COMPONENT_ERROR")
        )]
    );
}

const WEB_CATALOG: &str = "aimpact-inc/fin-ui/finance-web/v1";

/// A surface with one web-sourced block per gallery sample, its ID the sample's name.
fn web_surface(samples: &Map<String, Value>) -> Value {
    let names: Vec<&String> = samples.keys().collect();
    let mut components = vec![json!({ "id": "root", "component": "Column", "children": names })];
    for name in samples.keys() {
        components.push(json!({
            "id": name, "component": "WebSourced", "@catalogId": WEB_CATALOG, "title": format!("{name} title"),
            "snapshot": { "@path": format!("/bindings/{name}") },
        }));
    }
    json!({
        "version": "1.0",
        "createSurface": {
            "surfaceId": "finance.r1",
            "catalogId": "aimpact-inc/gen-ui/standard/v1",
            "components": components,
            "dataModel": { "bindings": samples, "status": {}, "ui": {} },
        }
    })
}

fn web_samples() -> Map<String, Value> {
    let source = include_str!("../../../examples/gallery/web-fixtures.ts");
    let json = source.split_once("= ").expect("an assignment").1;
    serde_json::from_str(json.trim().trim_end_matches(';')).expect("fixtures are JSON")
}

#[test]
fn a_web_sourced_block_is_marked_and_each_figure_opens_its_quote_and_page() {
    let samples = web_samples();
    let mut harness = Harness::new(web_surface(&samples));
    let options = FinanceCatalogOptions {
        allowed_origins: vec!["*".into()],
        ..FinanceCatalogOptions::default()
    };
    harness.english = CatalogRegistryHandle::with_standard();
    harness
        .english
        .with_mut(|r| {
            r.register_native_catalog(
                web_sourced_catalog_definition(),
                web_sourced_catalog(options),
            )
        })
        .expect("the web-sourced catalog registers");
    let mut app = harness.start();
    app.wait_for(&block("kpi")).expect("the surface is drawn");
    let count = |app: &Headless, selector: String| app.screen().count(&selector).expect("count");
    for name in samples.keys() {
        let within = |text: &str| format!("{} >> text:{text}", block(name));
        for shown in [
            "From the web · not verified",
            "As of 2025-12-31",
            &format!("{name} title"),
        ] {
            assert_eq!(count(&app, within(shown)), 1, "{name}: {shown}");
        }
        assert_eq!(count(&app, within("Data as of 2025-12-31")), 0, "{name}");
    }

    let kpi = |rest: &str| format!("{} >> {rest}", block("kpi"));
    assert_eq!(count(&app, kpi("id:web-figures")), 0);
    app.press(&kpi("id:web-quotes")).expect("list the figures");
    // Cents on the page beside the whole units drawn.
    assert_eq!(count(&app, kpi("text:32.47 cents → CNY 0.3247")), 1);
    let quote = kpi("text:末期股息每股人民幣32.47分");
    assert_eq!(count(&app, quote.clone()), 0);
    app.press(&kpi("id:web-figure-/kpiStrip/items/1/value"))
        .expect("open a figure");
    assert_eq!(count(&app, quote), 1);
    let address = "https://news.example.com/markets/harbour-lighthouse-2025";
    app.press(&kpi(&format!("text:{address}")))
        .expect("press the page address");
    let opened = harness.opened.lock().expect("opened");
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0].url.as_str(), address);
    assert_eq!(*harness.diagnostics.lock().expect("diagnostics"), []);
}

#[test]
fn a_renderer_without_the_web_sourced_catalog_draws_no_figure() {
    // Only the finance catalog, as in a release before this one. The Host replaces the block with an upgrade notice
    // (`catalog/node/catalog.test.ts`); a surface that reaches the renderer without that stays blank.
    let harness = Harness::new(web_surface(&web_samples()));
    let mut app = harness.start();
    app.wait_for("text:in_chinese").expect("the app is drawn");
    let texts = app.screen().texts();
    assert!(!texts.iter().any(|t| t.contains("751.8")), "{texts:?}");
    assert!(!harness.diagnostics.lock().expect("diagnostics").is_empty());
}
