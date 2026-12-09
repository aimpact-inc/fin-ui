//! `<Treemap>`: a heat map, each tile's area its weight and its tint its move.

use nsh_core::prelude::*;

use super::spec::{TreemapItem, TreemapSnapshot};
use crate::base::{Locale, PriceConvention};
use crate::cards::common::{classes, cls};
use crate::cards::portfolio::{signed_percent, tone};

/// The props of [`Treemap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreemapProps {
    /// The tiles, as the tool returned them.
    pub snapshot: Prop<TreemapSnapshot>,
    /// The language of the figures (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// Which color a rise takes; the locale's by default.
    pub convention: Prop<Option<PriceConvention>>,
}

/// How strongly a move tints its tile: under 1% faint, under 3% medium, more solid.
#[must_use]
pub fn strength(change: f64) -> u8 {
    match change.abs() {
        c if c < 1.0 => 15,
        c if c < 3.0 => 40,
        _ => 100,
    }
}

/// Splits `items` (largest first) where the weight before is nearest half the total, so both sides are balanced.
#[must_use]
pub fn split(weights: &[f64]) -> usize {
    let total: f64 = weights.iter().sum();
    let mut best = (1, f64::INFINITY);
    let mut before = 0.0;
    for (i, w) in weights.iter().enumerate().take(weights.len() - 1) {
        before += w;
        let off = (before - total / 2.0).abs();
        if off < best.1 {
            best = (i + 1, off);
        }
    }
    best.0
}

fn tile(item: &TreemapItem, locale: Locale, convention: PriceConvention) -> View {
    let ink = tone(Some(item.change_percent), convention);
    let tint = ink.replace("text-", "bg-");
    let level = strength(item.change_percent);
    let (fill, words) = if item.change_percent == 0.0 {
        ("bg-muted".to_owned(), "text-foreground")
    } else if level == 100 {
        (tint, "text-white")
    } else {
        (format!("{tint}/{level}"), "text-foreground")
    };
    view()
        .flex_grow(item.weight.max(0.0) as f32)
        .basis(px(0.0))
        .app_class(classes(format!(
            "min-h-0 min-w-0 items-center justify-center overflow-hidden rounded-sm p-1 {fill}"
        )))
        .child(
            text(item.label.clone())
                .number_of_lines(1)
                .app_class(classes(format!("text-xs font-semibold {words}"))),
        )
        .child(
            text(signed_percent(Some(item.change_percent), locale))
                .number_of_lines(1)
                .app_class(classes(format!("text-xs tabular-nums {words}"))),
        )
}

/// Halves the tiles by weight, side by side, alternating rows and columns, so each keeps an area to its weight.
fn layout(
    items: &[TreemapItem],
    across: bool,
    locale: Locale,
    convention: PriceConvention,
) -> View {
    if items.len() == 1 {
        return tile(&items[0], locale, convention);
    }
    let at = split(&items.iter().map(|i| i.weight).collect::<Vec<_>>());
    let (a, b) = items.split_at(at);
    let weight = |part: &[TreemapItem]| part.iter().map(|i| i.weight.max(0.0)).sum::<f64>() as f32;
    view()
        .app_class(cls(if across {
            "min-h-0 min-w-0 flex-row gap-0.5"
        } else {
            "min-h-0 min-w-0 gap-0.5"
        }))
        .child(
            view()
                .flex_grow(weight(a))
                .basis(px(0.0))
                .app_class(cls("min-h-0 min-w-0"))
                .child(layout(a, !across, locale, convention)),
        )
        .child(
            view()
                .flex_grow(weight(b))
                .basis(px(0.0))
                .app_class(cls("min-h-0 min-w-0"))
                .child(layout(b, !across, locale, convention)),
        )
        .flex_grow(1.0)
}

/// The tiles largest first, halved by weight into rows and columns; a rise tinted in the rise color, a fall in the
/// fall color, stronger the larger the move, with the name and move on each. The app's class sets the height (`h-72`
/// by default).
#[component]
pub fn Treemap(props: TreemapProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let convention = PriceConvention::resolve(props.convention.get(), locale);
        props.snapshot.with(|s| {
            let mut items: Vec<TreemapItem> =
                s.items.iter().filter(|i| i.weight > 0.0).cloned().collect();
            items.sort_by(|a, b| b.weight.total_cmp(&a.weight));
            view()
                .app_class(cls("h-72"))
                .children((!items.is_empty()).then(|| layout(&items, true, locale, convention)))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_split_balances_the_weights() {
        assert_eq!(split(&[5.0, 3.0, 2.0]), 1);
        assert_eq!(split(&[4.0, 3.0, 2.0, 1.0]), 1);
        assert_eq!(split(&[3.0, 3.0, 2.0, 2.0]), 2);
        assert_eq!(split(&[1.0, 1.0]), 1);
    }

    #[test]
    fn a_larger_move_tints_more() {
        assert_eq!(strength(0.36), 15);
        assert_eq!(strength(-2.4), 40);
        assert_eq!(strength(4.62), 100);
    }
}
