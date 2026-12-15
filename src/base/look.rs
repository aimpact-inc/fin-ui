//! The classes of the generic primitives. fin-ui's own by default; nsh-design's recipes with the `nsh-design` feature,
//! which follow the app's `ControlDefaults` live, so call them inside a class closure.

#[cfg(not(feature = "nsh-design"))]
pub(super) use own::*;
#[cfg(feature = "nsh-design")]
pub(super) use recipes::*;

#[cfg(not(feature = "nsh-design"))]
mod own {
    use nsh_core::prelude::SharedString;

    use crate::base::Tone;

    pub fn card() -> SharedString {
        "gap-3 rounded-xl border border-border bg-card p-4".into()
    }

    pub fn card_title() -> SharedString {
        "text-sm font-semibold text-card-foreground".into()
    }

    pub fn badge(tone: Tone) -> SharedString {
        let frame = match tone {
            Tone::Neutral => "bg-secondary border-secondary",
            Tone::Outline => "border-border",
            Tone::Primary => "bg-primary border-primary",
            Tone::Warning => "border-warning",
        };
        format!("flex-row items-center self-start rounded-md border px-1.5 py-0.5 {frame}").into()
    }

    pub fn badge_text(tone: Tone) -> SharedString {
        let ink = match tone {
            Tone::Neutral => "text-secondary-foreground",
            Tone::Outline => "text-foreground",
            Tone::Primary => "text-primary-foreground",
            Tone::Warning => "text-warning",
        };
        format!("text-xs font-medium {ink}").into()
    }

    pub fn track() -> SharedString {
        "flex-row self-start gap-0.5 rounded-lg bg-muted p-0.5".into()
    }

    pub fn thumb() -> SharedString {
        "inset-y-0.5 rounded-md bg-background shadow-sm".into()
    }

    pub fn segment() -> SharedString {
        "rounded-md px-2.5 py-1".into()
    }

    pub fn segment_text(on: bool) -> SharedString {
        if on {
            "text-xs font-medium text-foreground".into()
        } else {
            "text-xs font-medium text-muted-foreground".into()
        }
    }
}

#[cfg(feature = "nsh-design")]
mod recipes {
    use nsh_core::prelude::SharedString;
    use nsh_design::native::{tab_style, tabs_style};
    use nsh_design::recipes::{
        BadgeVariant, CardSize, badge_style, card_style, card_title_classes,
    };

    use crate::base::Tone;

    const CARD_SIZE: CardSize = CardSize::Sm;

    const fn variant(tone: Tone) -> BadgeVariant {
        match tone {
            Tone::Neutral => BadgeVariant::Secondary,
            Tone::Outline => BadgeVariant::Outline,
            Tone::Primary => BadgeVariant::Default,
            Tone::Warning => BadgeVariant::Warning,
        }
    }

    pub fn card() -> SharedString {
        card_style().size(CARD_SIZE).class().into()
    }

    pub fn card_title() -> SharedString {
        card_title_classes(CARD_SIZE).into()
    }

    pub fn badge(tone: Tone) -> SharedString {
        badge_style().variant(variant(tone)).box_class().into()
    }

    pub fn badge_text(tone: Tone) -> SharedString {
        badge_style().variant(variant(tone)).text_class().into()
    }

    pub fn track() -> SharedString {
        tabs_style().list_class().into()
    }

    pub fn thumb() -> SharedString {
        tabs_style().indicator_class().into()
    }

    pub fn segment() -> SharedString {
        tab_style().box_class().into()
    }

    pub fn segment_text(on: bool) -> SharedString {
        tab_style().selected(on).text_class().into()
    }
}
