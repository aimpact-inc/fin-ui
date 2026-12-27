//! Finance data and rendering bounds of the snapshot contract.
//!
//! fin-ui owns these bounds; `packages/fin-ui-spec` exports them as `FIN_UI_LIMITS`. Host quotas (argument and item
//! bytes, widgets and revisions per turn, issue counts, JSON depth) and generic base-widget limits belong to the Host
//! and are not defined here.

macro_rules! limits {
    ($($(#[doc = $doc:literal])+ $name:ident = $value:expr;)+) => {
        $(
            $(#[doc = $doc])+
            pub const $name: usize = $value;
        )+

        /// Every bound above, in declaration order: `(name, value, doc)`.
        pub const LIMITS: &[(&str, usize, &str)] = &[$((stringify!($name), $name, concat!($($doc),+))),+];
    };
}

limits! {
    /// Maximum series points.
    SERIES_POINTS = 250;

    /// Maximum series per chart.
    SERIES_PER_CHART = 5;

    /// Maximum relative trend series.
    RELATIVE_TREND_SERIES = 6;

    /// Minimum number of requested metrics in a metric comparison.
    COMPARE_METRICS_MIN = 2;
    /// Maximum number of requested metrics in a metric comparison.
    COMPARE_METRICS_MAX = 3;

    /// Maximum statement metrics.
    STATEMENT_METRICS = 30;

    /// Maximum statement periods.
    STATEMENT_PERIODS = 2;

    /// Maximum peer metrics.
    PEER_METRICS = 3;

    /// Maximum metric table rows.
    TABLE_ROWS = 50;

    /// Maximum metric table columns, the metric name column included.
    TABLE_COLUMNS = 8;

    /// Maximum snapshot rows.
    SNAPSHOT_ROWS = 50;

    /// Minimum number of KPIs.
    KPIS_MIN = 2;
    /// Maximum number of KPIs.
    KPIS_MAX = 6;

    /// Minimum number of values on a sensitivity axis.
    SENSITIVITY_AXIS_MIN = 2;
    /// Maximum number of values on a sensitivity axis.
    SENSITIVITY_AXIS_MAX = 9;

    /// Maximum web pages one web-sourced view cites.
    WEB_SOURCES = 20;

    /// Maximum quotes of one web-sourced view.
    WEB_QUOTES = 200;

    /// Maximum length of a quote from a web page.
    WEB_QUOTE_CHARS = 200;

    /// Maximum label length.
    LABEL_CHARS = 120;

    /// Maximum length of finance notes and terms.
    FINANCE_DETAIL_CHARS = 240;

    /// Maximum identifier length.
    IDENTIFIER_CHARS = 64;

    /// Maximum URL length.
    URL_CHARS = 2048;

    /// Minimum significant digits of a price (a venue's tick precision).
    PRICE_DIGITS_MIN = 1;
    /// Maximum significant digits of a price: what binary64 carries.
    PRICE_DIGITS_MAX = 17;

    /// Maximum decimal places of an asset amount.
    DECIMALS_MAX = 100;

    /// Minimum hours between funding settlements.
    FUNDING_INTERVAL_HOURS_MIN = 1;
    /// Maximum hours between funding settlements.
    FUNDING_INTERVAL_HOURS_MAX = 8;

    /// Minimum strength step of a signal.
    SIGNAL_STRENGTH_MIN = 1;
    /// Maximum strength step of a signal.
    SIGNAL_STRENGTH_MAX = crate::core::signals::STRENGTH_STEPS as usize;
}
