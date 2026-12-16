use nsh_core::prelude::*;

/// A security's display name in each language fin-ui writes: zh-HK reads the Traditional Chinese name.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SecurityNames {
    /// English name.
    pub en: SharedString,
    /// Simplified Chinese name.
    pub zh_hans: SharedString,
    /// Traditional Chinese name.
    pub zh_hant: SharedString,
}

/// A security's profile as the data tool returned it: its names, symbol and listing. It carries no price.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[prop(exact)]
pub struct SecuritySummarySnapshot {
    /// ISO date or UTC timestamp of the profile.
    pub as_of: SharedString,
    /// Security code, such as `0700.HK`.
    pub symbol: SharedString,
    /// Display names, one per language.
    pub names: SecurityNames,
    /// The exchange it lists on, as the data tool names it.
    pub exchange: SharedString,
    /// The market or board it trades in, as the data tool names it.
    pub market: SharedString,
    /// Three-letter code of its trading currency.
    pub currency: SharedString,
    /// The data source's display name, as the data tool gave it ("HKEX filings"), when it names one.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}
