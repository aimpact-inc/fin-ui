//! Whether a table's columns fit the width it is given, and how: columns share the width by weight, but none gets
//! narrower than what it holds.

use super::ledger::is_wide;

/// How a table lays its columns out in the width it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableFit {
    /// Every header and cell on one line.
    #[default]
    OneLine,
    /// Too narrow for that: headers take two lines and the columns stand closer.
    Compact,
    /// Too narrow for either: the columns share the width by weight alone, and long text is cut.
    Cut,
}

/// The least width of each column, in points, in the two layouts that cut nothing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColumnFloors {
    pub one_line: Vec<f32>,
    pub compact: Vec<f32>,
}

impl ColumnFloors {
    /// The layout for `width` points, where the gaps between columns take `gaps` points in all: `[one line, compact]`.
    /// Before the first layout the width is 0, which reads as one line, the usual form.
    #[must_use]
    pub fn fit(&self, width: f32, gaps: [f32; 2]) -> TableFit {
        let needs = |floors: &[f32], gaps: f32| floors.iter().sum::<f32>() + gaps;
        if width <= 0.0 || needs(&self.one_line, gaps[0]) <= width {
            TableFit::OneLine
        } else if needs(&self.compact, gaps[1]) <= width {
            TableFit::Compact
        } else {
            TableFit::Cut
        }
    }

    /// The least widths under `fit`; none where text is cut.
    #[must_use]
    pub fn of(&self, fit: TableFit) -> &[f32] {
        match fit {
            TableFit::OneLine => &self.one_line,
            TableFit::Compact => &self.compact,
            TableFit::Cut => &[],
        }
    }
}

/// `text` in the two lines whose wider one is narrowest, broken at a space or between CJK characters; `None` where no
/// break makes it narrower. A break inside a CJK word leaves at least two characters on each line.
pub fn two_lines(text: &str, measure: impl Fn(&str) -> f32) -> Option<(&str, &str)> {
    let mut best = None;
    let mut least = measure(text);
    let mut before = ' ';
    for (at, c) in text.char_indices() {
        let (first, second) = text.split_at(at);
        let at_space = before == ' ';
        let in_word = is_wide(before)
            && is_wide(c)
            && first.chars().count() > 1
            && second.chars().count() > 1;
        before = c;
        if at > 0 && (at_space || in_word) {
            let lines = (first.trim_end(), second.trim_start());
            let width = measure(lines.0).max(measure(lines.1));
            if width < least {
                least = width;
                best = Some(lines);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::layout::text_em;

    #[test]
    fn a_table_goes_compact_before_it_cuts() {
        let floors = ColumnFloors {
            one_line: vec![60.0, 40.0],
            compact: vec![40.0, 30.0],
        };
        let fit = |width| floors.fit(width, [12.0, 8.0]);
        assert_eq!(fit(0.0), TableFit::OneLine);
        assert_eq!(fit(112.0), TableFit::OneLine);
        assert_eq!(fit(111.0), TableFit::Compact);
        assert_eq!(fit(78.0), TableFit::Compact);
        assert_eq!(fit(77.0), TableFit::Cut);
        assert!(floors.of(TableFit::Cut).is_empty());
    }

    #[test]
    fn two_lines_break_at_spaces_and_between_cjk_characters_but_leave_none_alone() {
        let lines = |text| two_lines(text, |t: &str| text_em(t) as f32);
        assert_eq!(lines("Effective gearing"), Some(("Effective", "gearing")));
        assert_eq!(lines("Outstanding"), None);
        assert_eq!(lines("引伸波幅"), Some(("引伸", "波幅")));
        assert_eq!(lines("代码 · 发行商"), Some(("代码 ·", "发行商")));
        assert_eq!(lines("行使价"), None);
        assert_eq!(lines(""), None);
    }
}
