//! `<AsOf>`: the date a card's data is from, and a muted staleness disclosure once it is past its freshness window.

use nsh_core::prelude::*;

use super::badge::{Tone, badge};
use super::card::cls;
use super::locale::Locale;

/// The props of [`AsOf`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AsOfProps {
    /// ISO date of the data, as the data tool gave it.
    pub date: Prop<SharedString>,
    /// Whether the data is past its freshness window. The window depends on the dataset (a daily price, a yearly
    /// report), so the Host or the data tool judges it; the component reads no clock. Fresh when not given.
    #[prop(default)]
    pub stale: Prop<bool>,
    /// The data's age in days, as the Host counted it. It only words the disclosure of stale data.
    pub stale_days: Prop<Option<u32>>,
    /// The language the line is written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// The as-of line; stale data adds a warning-toned disclosure (text, not color alone).
#[component]
pub fn AsOf(props: AsOfProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let disclosure = locale.staleness(props.stale.get(), props.stale_days.get());
        view()
            .app_class(cls("flex-row flex-wrap items-center gap-1.5"))
            .child(
                text(locale.as_of(&props.date.get()))
                    .app_class(cls("text-xs text-muted-foreground")),
            )
            .children(disclosure.map(|d| badge(d, Tone::Warning)))
    })
}
