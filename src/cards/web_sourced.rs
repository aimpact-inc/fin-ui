//! `<WebSourced snapshot={…} />`: a fin-ui view over figures that a model read on public web pages. The mark, the
//! sites and the dates stand over the drawing; under it each figure opens the words of the page and its address.

use std::rc::Rc;

use nsh_core::prelude::*;

use super::common::cls;
use super::data::{WebModel, WebSourceModel, WebView, web_model};
use super::event_timeline::https_origin;
use super::kpi_strip::kpi_strip;
use super::labels::{WebLabels, web};
use super::metric_table::metric_table_card;
use super::spec::WebSourcedSnapshot;
use crate::base::{Locale, PriceConvention, Tone, badge};
use crate::charts::finance::{peer_comparison_chart, statement_chart};

/// The entry of `allowed_origins` that lets every page address open.
const ANY_ORIGIN: &str = "*";

/// The props of [`WebSourced`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WebSourcedProps {
    /// The view, its figures' page wording and the pages, as the Host accepted them. One that
    /// [`web_model`](super::data::web_model) refuses draws nothing.
    pub snapshot: Prop<WebSourcedSnapshot>,
    /// The language the figures and words are in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
    /// The `https` origins the app opens (`https://example.com`), or `*` when it opens any page in a panel of its
    /// own. Any other address reads as plain text; the app still checks every URL it is asked to open.
    #[prop(default)]
    pub allowed_origins: Prop<Vec<SharedString>>,
}

/// What the reader asks of a web-sourced view.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WebSourcedEvent {
    /// A page address was pressed. The app checks the URL again before it opens it.
    #[args(url)]
    OpenLink(SharedString),
}

/// Whether the app opens `url`.
fn opens(url: &str, allowed: &[SharedString]) -> bool {
    let web = url.starts_with("https://") || url.starts_with("http://");
    let any = allowed.iter().any(|o| o.as_str() == ANY_ORIGIN);
    (web && any) || https_origin(url).is_some_and(|o| allowed.iter().any(|a| a.as_str() == o))
}

fn muted(content: impl Into<SharedString>) -> Text {
    text(content.into()).app_class(cls("text-xs text-muted-foreground"))
}

/// The view, drawn by the component that draws a verified snapshot of its kind.
fn drawing(view: WebView, locale: Locale, convention: Option<PriceConvention>) -> AnyElement {
    match view {
        WebView::KpiStrip(s) => kpi_strip()
            .snapshot(s)
            .locale(locale)
            .convention(convention)
            .into_element(),
        WebView::MetricTable(s) => metric_table_card()
            .snapshot(s)
            .locale(locale)
            .into_element(),
        WebView::StatementChart(s) => statement_chart()
            .snapshot(s)
            .locale(locale)
            .convention(convention)
            .into_element(),
        WebView::PeerComparison(s) => peer_comparison_chart()
            .snapshot(s)
            .locale(locale)
            .convention(convention)
            .into_element(),
    }
}

/// The page a quote is from: its site and dates, and its address, a link only when the app opens it.
fn page(source: &WebSourceModel, words: &WebLabels, link: Option<Rc<dyn Fn()>>) -> View {
    let mut facts = vec![source.site.clone()];
    facts.extend(source.published.as_deref().map(words.published_on));
    facts.push((words.captured_on)(&source.captured));
    let address = text(source.url.clone()).number_of_lines(1);
    let address = match link {
        Some(open) => view()
            .role(AccessibilityRole::Link)
            .accessible(true)
            .label(source.url.clone())
            .on_press(move |_: &PressEvent| open())
            .child(address.app_class(cls("text-xs text-primary underline"))),
        None => view().child(address.app_class(cls("text-xs text-muted-foreground"))),
    };
    view().child(muted(facts.join(" · "))).child(address)
}

/// A view over figures read on web pages.
#[component]
pub fn WebSourced(props: WebSourcedProps, cx: Scope<WebSourcedEvent>) -> impl IntoElement {
    let listed = signal(false);
    let opened = signal(None::<String>);
    dynamic(move || {
        let locale = props.locale.get();
        let Ok(model) = props.snapshot.with(|s| web_model(s, locale)) else {
            return view();
        };
        let words = web(locale);
        let row_names = model.row_names(locale);
        let WebModel {
            view: drawn,
            mark,
            facts,
            figures,
            sources,
        } = model;
        let count = figures.len();
        let figures = Rc::new(figures);
        let list = dynamic(move || {
            if !listed.get() {
                return view();
            }
            let open = opened.get();
            let rows = figures.iter().map(|figure| {
                let pointer = figure.pointer.clone();
                let is_open = open.as_deref() == Some(pointer.as_str());
                let differs = figure.label.trim() != figure.row.trim();
                let head = view()
                    .role(AccessibilityRole::Button)
                    .accessible(true)
                    .focusable(true)
                    .test_id(&format!("web-figure-{pointer}"))
                    .on_press(move |_: &PressEvent| {
                        opened.set((!is_open).then(|| pointer.clone()));
                    })
                    .app_class(cls(
                        "flex-row flex-wrap items-center justify-between gap-x-3 rounded-md px-1 py-1 hover:bg-accent",
                    ))
                    .child(
                        view()
                            .child(
                                text(figure.name.clone())
                                    .app_class(cls("text-xs text-foreground")),
                            )
                            .children(differs.then(|| muted(figure.row.clone()))),
                    )
                    .child(
                        text(figure.wording())
                            .app_class(cls("text-xs tabular-nums text-foreground")),
                    );
                let quotes = is_open.then(|| {
                    let quotes = figure.quotes.iter().map(|quote| {
                        let source = &sources[quote.source];
                        let url = SharedString::from(source.url.clone());
                        let link = props.allowed_origins.with(|a| opens(&url, a)).then(|| {
                            Rc::new(move || cx.emit(WebSourcedEvent::OpenLink(url.clone())))
                                as Rc<dyn Fn()>
                        });
                        view()
                            .app_class(cls("gap-0.5 border-l-2 border-border pl-2"))
                            .child(
                                text(quote.text.clone())
                                    .app_class(cls("text-sm text-foreground")),
                            )
                            .child(page(source, words, link))
                    });
                    view()
                        .app_class(cls("gap-2 px-1 pb-2"))
                        .children(quotes.collect::<Vec<_>>())
                });
                view().child(head).children(quotes)
            });
            view()
                .test_id("web-figures")
                .children(rows.collect::<Vec<_>>())
        });
        view()
            .app_class(cls("gap-2"))
            .child(
                view()
                    .app_class(cls("flex-row flex-wrap items-center gap-x-2 gap-y-1"))
                    .child(badge(mark, Tone::Warning))
                    .children(facts.into_iter().map(muted).collect::<Vec<_>>()),
            )
            .child(drawing(drawn, locale, props.convention.get()))
            .children(row_names.map(muted))
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .accessible(true)
                    .focusable(true)
                    .test_id("web-quotes")
                    .on_press(move |_: &PressEvent| listed.update(|on| *on = !*on))
                    .app_class(cls("self-start rounded-md px-1 py-1 hover:bg-accent"))
                    .child(
                        text(move || {
                            let mark = if listed.get() { "▾" } else { "▸" };
                            SharedString::from(format!("{mark} {} {count}", words.quotes))
                        })
                        .app_class(cls("text-xs font-medium text-foreground")),
                    ),
            )
            .child(list)
    })
}
