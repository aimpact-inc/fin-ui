//! `<BondTermsCard>`: grouped bond reference terms and indenture details, with a segmented
//! section switch when more than one section is present.

use nsh_core::prelude::*;

use super::labels::bond_labels;
use super::spec::{BondTermItem, BondTermsSnapshot};
use crate::base::{Locale, segmented};
use crate::cards::common::{cls, value_text};
use crate::core::format::NO_VALUE;

/// The props of [`BondTermsCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BondTermsCardProps {
    /// Grouped bond issuance, structure, and covenant terms, as the data tool returned them.
    pub snapshot: Prop<BondTermsSnapshot>,
    /// The language empty-state and missing-value labels are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
}

/// Clamps `selected` into `0..len`, returning `None` when a snapshot has no sections.
#[must_use]
pub(crate) fn active_section_index(len: usize, selected: usize) -> Option<usize> {
    if len == 0 {
        None
    } else {
        Some(selected.min(len - 1))
    }
}

/// Normalizes a term value for display, turning blank or legacy dash placeholders into
/// [`NO_VALUE`] so missing entries render with accessible blank semantics.
#[must_use]
pub(crate) fn normalize_term_value(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.is_empty() || matches!(trimmed, "-" | "--") {
        NO_VALUE
    } else {
        trimmed
    }
}

/// Renders one 2-column label/value term row separated by a hairline rule.
fn term_row(item: &BondTermItem, locale: Locale) -> View {
    let value = normalize_term_value(&item.value);
    view()
        .app_class(cls(
            "flex-row items-start gap-3 border-b border-border py-2",
        ))
        .child(
            view()
                .flex_grow(1.0)
                .basis(px(0.0))
                .app_class(cls("items-start"))
                .child(text(item.label.clone()).app_class(cls("text-xs text-muted-foreground"))),
        )
        .child(
            view()
                .flex_grow(1.5)
                .basis(px(0.0))
                .app_class(cls("items-end"))
                .child(value_text(
                    value.to_owned(),
                    "text-right text-sm tabular-nums text-foreground",
                    locale,
                )),
        )
}

/// Grouped bond reference terms with a segmented switcher (when multiple sections exist) over
/// 2-column label/value rows.
#[component]
pub fn BondTermsCard(props: BondTermsCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let selected = signal(0usize);
    let switch = dynamic(move || {
        props.snapshot.with(|s| {
            (s.sections.len() > 1).then(|| {
                segmented(
                    s.sections.iter().map(|sec| sec.title.clone()).enumerate(),
                    selected,
                )
            })
        })
    });
    let shown = dynamic(move || {
        let locale = props.locale.get();
        let w = bond_labels(locale);
        props.snapshot.with(|s| {
            let Some(idx) = active_section_index(s.sections.len(), selected.get()) else {
                return view().child(
                    text(w.empty).app_class(cls("py-4 text-center text-sm text-muted-foreground")),
                );
            };
            let section = &s.sections[idx];
            let single_title =
                (s.sections.len() == 1 && !section.title.trim().is_empty()).then(|| {
                    text(section.title.clone())
                        .number_of_lines(1)
                        .app_class(cls("pb-1 text-xs font-medium text-muted-foreground"))
                });
            if section.items.is_empty() {
                return view().app_class(cls("gap-1")).children(single_title).child(
                    text(w.empty).app_class(cls("py-4 text-center text-sm text-muted-foreground")),
                );
            }
            let rows = section
                .items
                .iter()
                .map(|item| term_row(item, locale))
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-0"))
                .children(single_title)
                .children(rows)
        })
    });
    view().app_class(cls("gap-3")).child(switch).child(shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_section_index_clamps_to_available_sections() {
        assert_eq!(active_section_index(0, 0), None);
        assert_eq!(active_section_index(0, 2), None);
        assert_eq!(active_section_index(1, 0), Some(0));
        assert_eq!(active_section_index(1, 4), Some(0));
        assert_eq!(active_section_index(3, 1), Some(1));
        assert_eq!(active_section_index(3, 5), Some(2));
    }

    #[test]
    fn normalize_term_value_maps_empty_and_dash_placeholders_to_no_value() {
        assert_eq!(normalize_term_value(""), NO_VALUE);
        assert_eq!(normalize_term_value("   "), NO_VALUE);
        assert_eq!(normalize_term_value("-"), NO_VALUE);
        assert_eq!(normalize_term_value(" -- "), NO_VALUE);
        assert_eq!(normalize_term_value(" A- "), "A-");
        assert_eq!(normalize_term_value("2030-05-15"), "2030-05-15");
    }
}
