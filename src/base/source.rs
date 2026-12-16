//! `<SourceLine>`: where a card's data is from, as the data tool named its source, beside the card's as-of line.

use nsh_core::prelude::*;

use super::card::cls;
use super::locale::Locale;

/// The props of [`SourceLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SourceLineProps {
    /// The source's display name, as the data tool gave it ("HKEX filings").
    pub source: Prop<SharedString>,
    /// The language the line is written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// The muted "Source: …" line of `source`, in `locale`.
pub fn source_text(source: &str, locale: Locale) -> Text {
    text(locale.source(source)).app_class(cls("text-xs text-muted-foreground"))
}

/// The source line of a card.
#[component]
pub fn SourceLine(props: SourceLineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || source_text(&props.source.get(), props.locale.get()))
}
