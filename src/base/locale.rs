//! The two settings every card reads: the language its figures are written in, and which color a rise takes.

use nsh_core::prelude::*;

use crate::core::format;
use crate::core::kline::UtcDateTime;

/// The language of a card's figures and words. `en`, `zh-Hans` and `zh-Hant` match `RoleLocale` in byok-sdk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum Locale {
    /// English: K / M / B scales.
    #[default]
    En,
    /// Simplified Chinese: 万 / 亿 scales, and a rise is red by default.
    #[prop(rename = "zh-Hans")]
    ZhHans,
    /// Traditional Chinese: 萬 / 億 / 萬億 scales.
    #[prop(rename = "zh-Hant")]
    ZhHant,
    /// Traditional Chinese in Hong Kong market terms (開市, 股東應佔溢利): the zh-Hant scales.
    #[prop(rename = "zh-HK")]
    ZhHk,
}

impl Locale {
    /// The formatter's locale.
    #[must_use]
    pub const fn format(self) -> format::Locale {
        match self {
            Self::En => format::Locale::En,
            Self::ZhHans => format::Locale::ZhHans,
            Self::ZhHant | Self::ZhHk => format::Locale::ZhHant,
        }
    }

    /// What a screen reader says of a blank value (`noValueLabel` in byok-sdk): a missing value shows as nothing.
    #[must_use]
    pub const fn no_value(self) -> &'static str {
        match self {
            Self::En => "No value",
            Self::ZhHans => "无数据",
            Self::ZhHant => "無資料",
            Self::ZhHk => "無數據",
        }
    }

    /// The spoken label of a shown value: [`Self::no_value`] for a blank one, a price's subscript zero count
    /// written out ([`format::spoken_digits`]), else none (the text itself is read).
    #[must_use]
    pub fn spoken(self, text: &str) -> Option<SharedString> {
        if text == format::NO_VALUE {
            return Some(SharedString::from(self.no_value()));
        }
        format::spoken_digits(text).map(SharedString::from)
    }

    /// The footnote under every card: when its data is from, its date written by [`Self::date`].
    #[must_use]
    pub fn as_of(self, date: &str) -> String {
        let date = Self::date(date);
        match self {
            Self::En => format!("As of {date}"),
            Self::ZhHans => format!("数据截至 {date}"),
            Self::ZhHant => format!("資料截至 {date}"),
            Self::ZhHk => format!("數據截至 {date}"),
        }
    }

    /// A date as the data tool gave it, or a UTC instant (`2026-12-04T08:00:00Z`) to the minute,
    /// `2026-12-04 08:00 UTC`.
    #[must_use]
    pub fn date(date: &str) -> String {
        UtcDateTime::parse(date).map_or_else(|| date.to_owned(), UtcDateTime::minute_text)
    }

    /// The line beside [`Self::as_of`] naming where the data is from, as the data tool named its source.
    #[must_use]
    pub fn source(self, name: &str) -> String {
        match self {
            Self::En => format!("Source: {name}"),
            Self::ZhHans => format!("数据来源：{name}"),
            Self::ZhHant => format!("資料來源：{name}"),
            Self::ZhHk => format!("數據來源：{name}"),
        }
    }

    /// The disclosure beside [`Self::as_of`] for data past its freshness window: none for fresh data, its age when
    /// `days` is given. `days` alone never marks data stale.
    #[must_use]
    pub fn staleness(self, stale: bool, days: Option<u32>) -> Option<String> {
        stale.then(|| match (self, days) {
            (Self::En, None) => "Out of date".to_owned(),
            (Self::En, Some(1)) => "1 day old".to_owned(),
            (Self::En, Some(n)) => format!("{n} days old"),
            (Self::ZhHans, None) => "数据已过时".to_owned(),
            (Self::ZhHans, Some(n)) => format!("已 {n} 天未更新"),
            (Self::ZhHant, None) => "資料已過時".to_owned(),
            (Self::ZhHant | Self::ZhHk, Some(n)) => format!("已 {n} 天未更新"),
            (Self::ZhHk, None) => "數據已過時".to_owned(),
        })
    }
}

/// Which color a rise takes. A card that is given none follows its locale: red for Simplified Chinese, green
/// otherwise. The ▲ / ▼ marks and signs say the same without color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum PriceConvention {
    /// A rise is green, a fall red.
    #[prop(rename = "green_up")]
    GreenUp,
    /// A rise is red, a fall green.
    #[prop(rename = "red_up")]
    RedUp,
}

impl PriceConvention {
    /// The convention a card follows: the one it was given, else its locale's.
    #[must_use]
    pub const fn resolve(given: Option<Self>, locale: Locale) -> Self {
        match (given, locale) {
            (Some(c), _) => c,
            (None, Locale::ZhHans) => Self::RedUp,
            (None, _) => Self::GreenUp,
        }
    }
}
