//! Column widths of a ledger whose cells are written text of any length: each column's floor and its share of the
//! room that is left, in em of the cell text.

/// An estimate of `text`'s width in em: 1 for CJK and full-width forms, 0.68 for a capital, 0.6 otherwise, 0.3 for a
/// space. For layout decisions made without font metrics.
#[must_use]
pub fn text_em(text: &str) -> f64 {
    text.chars()
        .map(|c| match c {
            ' ' => 0.3,
            'A'..='Z' => 0.68,
            c if is_wide(c) => 1.0,
            _ => 0.6,
        })
        .sum()
}

/// CJK and full-width forms, between which a line may break.
pub(super) fn is_wide(c: char) -> bool {
    matches!(
        c as u32,
        0x1100..=0x115F
            | 0x2460..=0x27BF
            | 0x2E80..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
    )
}

/// The narrowest a text column gets, so that CJK text never stands one character to a line.
const TEXT_FLOOR: f64 = 5.5;
/// A figure up to this long stays on one line; a longer one is a phrase, and wraps as text does.
const FIGURE_MAX: f64 = 11.0;
/// Room past this does not help a cell read better, so a long note takes no more of a short column's.
const NATURAL_MAX: f64 = 26.0;

/// The least width, in points, that a headline figure and its label read well in.
const FIGURE_CELL: f32 = 150.0;

/// One column's width: never under `floor`, and `share` of the room left once every column has its floor. `prose` is
/// set when a cell is a phrase, which reads from its start even in a column of figures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LedgerWidth {
    pub floor: f64,
    pub share: f64,
    pub prose: bool,
}

/// How many of `count` headline figures stand side by side in `width` points: as many as fit, one fewer when that
/// would leave a single figure alone on the last line.
#[must_use]
pub fn figures_per_line(count: usize, width: f32) -> usize {
    let fit = ((width / FIGURE_CELL) as usize).clamp(1, count.max(1));
    if fit > 2 && count % fit == 1 {
        fit - 1
    } else {
        fit
    }
}

/// The widths of columns whose texts (the header's and every cell's) are `columns`, each with whether it holds figures.
#[must_use]
pub fn ledger_widths<'a, C>(columns: impl IntoIterator<Item = (bool, C)>) -> Vec<LedgerWidth>
where
    C: IntoIterator<Item = &'a str>,
{
    columns
        .into_iter()
        .map(|(figures, texts)| {
            let (mut natural, mut word) = (0.0_f64, 0.0_f64);
            for text in texts {
                let width = text_em(text);
                natural = natural.max(width);
                word = word.max(if figures && width <= FIGURE_MAX {
                    width
                } else {
                    text.split(|c: char| c == ' ' || is_wide(c))
                        .map(text_em)
                        .fold(0.0, f64::max)
                        .min(FIGURE_MAX)
                });
            }
            let prose = natural > 1.5 * FIGURE_MAX;
            let natural = natural.min(NATURAL_MAX);
            let floor = word.max(natural.min(TEXT_FLOOR));
            LedgerWidth {
                floor,
                // The constant spreads the room over a ledger whose every column already fits.
                share: (natural - floor).max(0.0) + 1.0,
                prose,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_note_takes_the_room_and_a_short_figure_keeps_its_line() {
        let widths = ledger_widths([
            (false, vec!["公司", "NVIDIA"]),
            (true, vec!["自由現金流", "+$438 億"]),
            (
                false,
                vec!["2027 線索", "應收帳款 $810 億，1 月時為 $385 億"],
            ),
        ]);
        assert!(widths[1].floor >= text_em("+$438 億"));
        assert!(widths[2].share > widths[0].share && widths[2].share > widths[1].share);
        assert!(widths[2].floor < text_em("應收帳款 $810 億，1 月時為 $385 億"));
    }

    #[test]
    fn a_word_never_breaks_and_an_empty_column_still_has_a_width() {
        let widths = ledger_widths([(false, vec!["Company", "Semiconductor"]), (false, vec![""])]);
        assert!(widths[0].floor >= text_em("Semiconductor").min(FIGURE_MAX));
        assert!(widths[1].floor >= 0.0 && widths[1].share > 0.0);
    }

    #[test]
    fn a_paragraph_in_a_figure_column_wraps_as_text() {
        let widths = ledger_widths([(true, vec!["4.6%（9 月時為 4.1%）；中央趨勢 4.6%–4.9%"])]);
        assert!(widths[0].floor <= FIGURE_MAX);
        assert!(widths[0].prose);
    }

    #[test]
    fn no_figure_is_left_alone_on_the_last_line() {
        assert_eq!(figures_per_line(4, 640.0), 4);
        assert_eq!(figures_per_line(4, 492.0), 2);
        assert_eq!(figures_per_line(3, 492.0), 3);
        assert_eq!(figures_per_line(4, 100.0), 1);
    }
}
