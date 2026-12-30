//! How wide a table's text is, to find each column's least width ([`crate::core::layout::ColumnFloors`]).

use nsh_core::FadingEdge;
use nsh_core::prelude::*;

use crate::core::layout::two_lines;

/// The fonts of a table's text. The app's own may differ, so [`SLACK`] is added to each width.
const FIGURE: &str = "14px sans-serif";
const FIGURE_STRONG: &str = "600 14px sans-serif";
const SMALL: &str = "500 12px sans-serif";
const SLACK: f32 = 2.0;

/// The width of the widest of `texts` on one line in `font`.
pub(crate) fn widest<'a>(font: &str, texts: impl IntoIterator<Item = &'a str>) -> f32 {
    texts
        .into_iter()
        .map(|t| measure_text(font, t).0)
        .fold(0.0, f32::max)
}

/// `text` with every digit as wide as a tabular one.
fn tabular(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect()
}

/// The width of the widest of a column's `text-sm` tabular figures, `strong` ones semibold.
pub(crate) fn figures_width<'a>(texts: impl IntoIterator<Item = &'a str>, strong: bool) -> f32 {
    let font = if strong { FIGURE_STRONG } else { FIGURE };
    texts
        .into_iter()
        .map(|t| widest(font, [tabular(t).as_str()]))
        .fold(0.0, f32::max)
        + SLACK
}

/// The width of a `text-xs` header or label: `[on one line, on two]`.
pub(crate) fn small_widths(text: &str) -> [f32; 2] {
    let one = widest(SMALL, [text]);
    let two = two_lines(text, |t| widest(SMALL, [t])).map_or(one, |(a, b)| widest(SMALL, [a, b]));
    [one, two].map(|w| w + SLACK)
}

/// A `text-xs` header or label for a column of at least `width` points, broken in two where it does not fit on one line.
pub(crate) fn broken_label(label: &str, width: f32) -> SharedString {
    match two_lines(label, |t| widest(SMALL, [t])) {
        Some((first, second)) if small_widths(label)[0] > width => {
            format!("{first}\n{second}").into()
        }
        _ => label.to_owned().into(),
    }
}

/// How far columns fade out at an edge of their pane where more of them lie beyond.
const EDGE_FADE: f32 = 16.0;

/// The pane, `pane` points wide, that scrolls `lines` of columns `width` points wide sideways, from its end where
/// `from_end`. `moved` keeps how far the user left it from there, so that it stands where it was when the table is made
/// again, such as for a new price.
pub(crate) fn columns_pane(
    lines: Vec<View>,
    width: f32,
    pane: f32,
    from_end: bool,
    moved: Signal<f32>,
) -> impl IntoElement {
    let end = (width - pane).max(0.0);
    let start = if from_end { end } else { 0.0 };
    // The pane may have been narrower when the user left it, and not every platform keeps an offset within the content.
    let offset = (start + moved.get_untracked()).clamp(0.0, end);
    scroll()
        .horizontal()
        .flex_1()
        .fading_edge_length(|| FadingEdge::both(px(EDGE_FADE)))
        .content_offset(point(px(offset), px(0.0)))
        .on_scroll_end(move |offset: &Point<Points>| moved.set(offset.x.0 - start))
        .child(view().w(px(width)).children(lines))
}
