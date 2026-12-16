//! `<SecuritySummaryCard snapshot={…} />`: a security's profile, its name in the reader's language over its symbol,
//! exchange, market and currency. It carries no price.

use nsh_core::prelude::*;

use super::common::{cls, tile};
use super::data::{security_fields, security_name};
pub use super::spec::{SecurityNames, SecuritySummarySnapshot};
use crate::base::Locale;

/// The props of [`SecuritySummaryCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SecuritySummaryCardProps {
    /// The profile, as the data tool returned it.
    pub snapshot: Prop<SecuritySummarySnapshot>,
    /// The language the name and labels are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// A security's name over its listing.
#[component]
pub fn SecuritySummaryCard(
    props: SecuritySummaryCardProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        props.snapshot.with(|s| {
            let fields = security_fields(s, locale)
                .into_iter()
                .map(|(label, value)| {
                    tile(
                        label,
                        text(value.to_owned())
                            .number_of_lines(1)
                            .app_class(cls("text-sm font-medium text-card-foreground")),
                    )
                })
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-3"))
                .child(
                    text(security_name(&s.names, locale).to_owned())
                        .number_of_lines(2)
                        .app_class(cls("text-lg font-semibold text-card-foreground")),
                )
                .child(
                    view()
                        .app_class(cls("flex-row flex-wrap gap-x-4 gap-y-2"))
                        .children(fields),
                )
        })
    })
}
