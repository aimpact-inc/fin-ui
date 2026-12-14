//! `<NewsFeed>`: headlines with their time, how they read for the holder, and the securities they concern.

use nsh_core::prelude::*;

use super::labels::research_labels;
use super::spec::NewsSnapshot;
use crate::base::{Locale, PriceConvention, Tilt, segmented, tilt_tag};
use crate::cards::common::{caption, classes, cls};
use crate::cards::portfolio::{signed_percent, tone};

/// The props of [`NewsFeed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NewsFeedProps {
    /// The headlines, as the news tool returned them.
    pub snapshot: Prop<NewsSnapshot>,
    /// The language of the chrome (English by default); headlines stay in the tool's words.
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color good news takes (a rise's); the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// Each headline under its time, with a sentiment tag, the securities it concerns and their moves, and its source;
/// a switch shows all, the positive or the negative ones.
#[component]
pub fn NewsFeed(props: NewsFeedProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let filter = signal(0usize);
    let switch = dynamic(move || {
        let w = research_labels(props.locale.get());
        segmented(
            [w.all.into(), w.positive.into(), w.negative.into()]
                .into_iter()
                .enumerate(),
            filter,
        )
    });
    let list = dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        let w = research_labels(locale);
        let wanted = [None, Some(Tilt::Positive), Some(Tilt::Negative)][filter.get().min(2)];
        props.snapshot.with(|s| {
            let items = s
                .items
                .iter()
                .filter(|i| wanted.is_none_or(|t| i.sentiment == t))
                .map(|i| {
                    let chips = i.symbols.iter().map(|sym| {
                        view()
                            .app_class(cls(
                                "flex-row items-center gap-1 rounded-md bg-muted px-1.5 py-0.5",
                            ))
                            .child(text(sym.name.clone()).app_class(cls("text-xs text-foreground")))
                            .children(sym.change_percent.map(|p| {
                                text(signed_percent(Some(p), locale)).app_class(classes(format!(
                                    "text-xs tabular-nums {}",
                                    tone(Some(p), convention)
                                )))
                            }))
                    });
                    view()
                        .app_class(cls("flex-row gap-3 border-b border-border py-2.5"))
                        .child(text(i.time.clone()).app_class(cls(
                            "w-12 pt-0.5 text-xs tabular-nums text-muted-foreground",
                        )))
                        .child(
                            view()
                                .app_class(cls("flex-1 gap-1.5"))
                                .child(
                                    text(i.title.clone()).app_class(cls("text-sm text-foreground")),
                                )
                                .child(
                                    view()
                                        .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
                                        .child(tilt_tag(i.sentiment, locale, convention))
                                        .children(chips.collect::<Vec<_>>())
                                        .child(caption(i.source.clone())),
                                ),
                        )
                })
                .collect::<Vec<_>>();
            view().children(items)
        })
    });
    view().app_class(cls("gap-2")).child(switch).child(list)
}
