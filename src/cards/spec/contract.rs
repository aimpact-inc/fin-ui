//! The value bounds and cross-field rules of the snapshot contract, beyond what the types themselves state.
//!
//! The types decide the shape: members, their wire names, which are required, nullable or optional, and the enum
//! spellings. [`CONTRACTS`] adds, per type, the bounds of single values ([`Check`]) and the rules that relate several
//! members ([`Rule`]). `packages/fin-ui-spec` projects both into its JSON Schema and validator; a test fails when the
//! committed package differs from this table and the types.
//!
//! A path names members from the type's own object by wire name, `/`-separated: `*` stands for every item of an
//! array or every value of a record, and a number for a tuple position (`points/*/0`).

use super::limits::*;

/// The bounds and rules of one type, by its Rust name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeContract {
    /// The type's name.
    pub name: &'static str,
    /// Bounds of single values, each at a path.
    pub checks: &'static [(&'static str, Check)],
    /// Rules relating several members.
    pub rules: &'static [Rule],
}

/// A string format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// A calendar date, `YYYY-MM-DD`.
    Date,
    /// A UTC timestamp, `YYYY-MM-DDTHH:MM:SSZ`.
    DateTime,
    /// A calendar date or a UTC timestamp.
    DateOrDateTime,
    /// A three-letter currency code, `[A-Z]{3}`.
    Currency,
    /// Digits as a page prints them: optional commas every three, optional decimal point.
    Digits,
    /// An `http` or `https` address without credentials.
    WebAddress,
    /// A SHA-256 digest in lowercase hexadecimal.
    Sha256,
}

/// A bound on the value at a path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Check {
    /// A string of `min..=max` characters: Unicode scalar values, as Rust's `chars()` and JSON Schema count them.
    Chars {
        /// Fewest characters.
        min: usize,
        /// Most characters.
        max: usize,
    },
    /// A string in a format.
    Format(Format),
    /// An array of `min..=max` items.
    Items {
        /// Fewest items.
        min: usize,
        /// Most items.
        max: usize,
    },
    /// A record whose keys have `min..=max` characters, counted as [`Check::Chars`] counts them.
    KeyChars {
        /// Fewest characters.
        min: usize,
        /// Most characters.
        max: usize,
    },
    /// A number in `min..=max`.
    Between(f64, f64),
    /// A number of at least this.
    AtLeast(f64),
    /// A number above zero.
    Positive,
    /// A string of at least one character, with no upper bound of its own: a model-written title, which the
    /// standard catalog's `title` schema bounds the same way.
    NonEmpty,
}

/// The order a sequence of dates must keep. ISO dates and timestamps compare as strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Each after the one before.
    StrictlyAscending,
    /// Each the same as or after the one before.
    Ascending,
    /// Each the same as or before the one before.
    Descending,
}

/// A rule relating several members of a type's object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rule {
    /// The items at `items` are unique: the items themselves (no `key`), or the members `key` of each.
    Unique {
        /// The array.
        items: &'static str,
        /// Members that together identify an item; empty for the item itself.
        key: &'static [&'static str],
    },
    /// The non-null members `members` differ by their members `key`.
    Distinct {
        /// The members compared.
        members: &'static [&'static str],
        /// Members that together identify one.
        key: &'static [&'static str],
    },
    /// Each record at `record` has exactly the strings at `ids` as keys.
    ExactKeys {
        /// The record (a `*` path names several).
        record: &'static str,
        /// The declared keys.
        ids: &'static str,
    },
    /// The items at `items`, by their member `key` (empty for the item itself), keep `order`.
    Ordered {
        /// The array.
        items: &'static str,
        /// The member compared.
        key: &'static str,
        /// The order.
        order: Order,
    },
    /// Each array at `items` has one item per item of `with`.
    Aligned {
        /// The array (a `*` path names several).
        items: &'static str,
        /// The array whose length it must have.
        with: &'static str,
        /// What one item of `with` is, for the message.
        each: &'static str,
    },
    /// Each array at `items` starts with a positive number.
    PositiveFirst {
        /// The array (a `*` path names several).
        items: &'static str,
    },
    /// Each array at `items` is empty or has at least two items.
    NotSingle {
        /// The array (a `*` path names several).
        items: &'static str,
    },
    /// When `when` is null, every value at `then` is null too.
    NullWithout {
        /// The member that may be null.
        when: &'static str,
        /// The values that must then be null.
        then: &'static str,
    },
    /// The string at `value` is one of the strings at `of`.
    MemberOf {
        /// The string.
        value: &'static str,
        /// The allowed strings.
        of: &'static str,
    },
    /// The number at `index`, when present, indexes the array at `items`.
    IndexOf {
        /// The index.
        index: &'static str,
        /// The array.
        items: &'static str,
    },
    /// Amount kinds among the strings at `kinds` need `unit`; amount and per-share kinds need `currency`.
    Scale {
        /// The metric kinds.
        kinds: &'static str,
    },
    /// Amount kinds among `metrics/*/kind` need `unit`; amount and per-share kinds need a currency for every
    /// company, the same one for all when `single_currency`.
    CompanyScale {
        /// Whether every company must report in one currency.
        single_currency: bool,
    },
    /// When the string at `when` is `is`, the string at `then` must be `must`.
    Requires {
        /// The member tested.
        when: &'static str,
        /// The value that triggers the rule.
        is: &'static str,
        /// The member constrained.
        then: &'static str,
        /// The value it must have.
        must: &'static str,
    },
    /// The members `fields` are allowed only when the string at `when` is one of `is`.
    OnlyWhen {
        /// The members allowed only then.
        fields: &'static [&'static str],
        /// The member tested.
        when: &'static str,
        /// The values that allow them.
        is: &'static [&'static str],
    },
    /// Each key of the record at `record` is an RFC 6901 pointer from this object to a null figure.
    NullPointers {
        /// The record.
        record: &'static str,
    },
    /// Exactly one of the optional members `members` is present.
    OneOf {
        /// The members.
        members: &'static [&'static str],
    },
    /// Nothing is present at `paths`.
    Absent {
        /// The paths that must select nothing.
        paths: &'static [&'static str],
    },
    /// The keys of the record at `record` are exactly the RFC 6901 pointers from this object to the values at `paths`
    /// that are not null, and there is at least one.
    PointerKeys {
        /// The record.
        record: &'static str,
        /// The values that need a key.
        paths: &'static [&'static str],
    },
    /// The links at `links` (`source`, `target`, `value`) flow forward: none from a node into itself, none closing a
    /// cycle, and none leaving a node with more than flows into it, except a node no link enters. Sums compare
    /// within [`FLOW_TOLERANCE`] of the inflow, so `0.1 + 0.2` may leave a node that takes in `0.3`.
    Flow {
        /// The array of links.
        links: &'static str,
    },
}

/// How far, relative to its inflow, a node's outflow may exceed it before [`Rule::Flow`] rejects it: a sum of decimal
/// amounts is not exact in binary.
pub const FLOW_TOLERANCE: f64 = 1e-9;

const ID: Check = Check::Chars {
    min: 1,
    max: IDENTIFIER_CHARS,
};
const ID_KEYS: Check = Check::KeyChars {
    min: 1,
    max: IDENTIFIER_CHARS,
};
const LABEL: Check = Check::Chars {
    min: 0,
    max: LABEL_CHARS,
};
const NAMED: Check = Check::Chars {
    min: 1,
    max: LABEL_CHARS,
};
const TITLE: Check = Check::NonEmpty;
const DETAIL: Check = Check::Chars {
    min: 0,
    max: FINANCE_DETAIL_CHARS,
};
const DATE: Check = Check::Format(Format::Date);
const TIMESTAMP: Check = Check::Format(Format::DateTime);
const DIGITS: Check = Check::Format(Format::Digits);
const CURRENCY: Check = Check::Format(Format::Currency);
const PRICE_DIGITS: Check = Check::Between(PRICE_DIGITS_MIN as f64, PRICE_DIGITS_MAX as f64);
const DECIMALS: Check = Check::Between(0.0, DECIMALS_MAX as f64);
const NOT_NEGATIVE: Check = Check::AtLeast(0.0);

/// Every figure a [`super::WebSourcedSnapshot`] can draw; the catalog declares the same paths as its evidence.
pub const WEB_FIGURES: &[&str] = &[
    "kpiStrip/items/*/value",
    "kpiStrip/items/*/change/value",
    "metricTable/cells/*/*/value",
    "statementChart/periods/*/metrics/*",
    "peerComparison/values/*/*",
];

const fn items(min: usize, max: usize) -> Check {
    Check::Items { min, max }
}

const UNIQUE_METRICS: Rule = Rule::Unique {
    items: "metrics",
    key: &["id"],
};
const UNIQUE_COMPANIES: Rule = Rule::Unique {
    items: "companies",
    key: &["code"],
};
const MISSING_REASONS: Rule = Rule::NullPointers {
    record: "missingReasons",
};

/// The bounds and rules of every type that has any.
pub const CONTRACTS: &[TypeContract] = &[
    TypeContract {
        name: "Metric",
        checks: &[("id", ID), ("label", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "Period",
        checks: &[("periodEnd", DATE)],
        rules: &[],
    },
    TypeContract {
        name: "MetricCompareSnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("values", ID_KEYS),
            ("source", NAMED),
        ],
        rules: &[
            UNIQUE_METRICS,
            Rule::ExactKeys {
                record: "values",
                ids: "metrics/*/id",
            },
            Rule::NullWithout {
                when: "previous",
                then: "values/*/previous",
            },
            Rule::Distinct {
                members: &["current", "previous"],
                key: &["periodEnd", "periodType"],
            },
            MISSING_REASONS,
        ],
    },
    TypeContract {
        name: "AmountMetric",
        checks: &[("id", ID), ("label", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "StatementPeriod",
        checks: &[("periodEnd", DATE), ("metrics", ID_KEYS)],
        rules: &[],
    },
    TypeContract {
        name: "StatementChartSnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("metrics", items(1, STATEMENT_METRICS)),
            ("periods", items(1, STATEMENT_PERIODS)),
            ("source", NAMED),
        ],
        rules: &[
            UNIQUE_METRICS,
            Rule::ExactKeys {
                record: "periods/*/metrics",
                ids: "metrics/*/id",
            },
            Rule::Unique {
                items: "periods",
                key: &["periodEnd", "periodType"],
            },
        ],
    },
    TypeContract {
        name: "Shareholder",
        checks: &[("name", LABEL), ("asOf", DATE)],
        rules: &[],
    },
    TypeContract {
        name: "ShareholdingSnapshot",
        checks: &[
            ("asOf", DATE),
            ("holders", items(0, SNAPSHOT_ROWS)),
            ("source", NAMED),
        ],
        rules: &[],
    },
    TypeContract {
        name: "EventLink",
        checks: &[
            ("label", LABEL),
            (
                "url",
                Check::Chars {
                    min: 0,
                    max: URL_CHARS,
                },
            ),
        ],
        rules: &[],
    },
    TypeContract {
        name: "FinanceEvent",
        checks: &[("date", DATE), ("title", LABEL), ("terms", DETAIL)],
        rules: &[],
    },
    TypeContract {
        name: "EventTimelineSnapshot",
        checks: &[
            ("asOf", DATE),
            ("events", items(0, SNAPSHOT_ROWS)),
            ("source", NAMED),
        ],
        rules: &[Rule::Ordered {
            items: "events",
            key: "date",
            order: Order::Descending,
        }],
    },
    TypeContract {
        name: "ChangeListEntry",
        checks: &[
            ("code", LABEL),
            ("name", LABEL),
            ("series", items(0, SERIES_POINTS)),
            ("note", DETAIL),
        ],
        rules: &[Rule::NotSingle { items: "series" }],
    },
    TypeContract {
        name: "ChangeListSnapshot",
        checks: &[
            ("asOf", DATE),
            ("items", items(0, SNAPSHOT_ROWS)),
            ("source", NAMED),
        ],
        rules: &[],
    },
    TypeContract {
        name: "Company",
        checks: &[("code", LABEL), ("name", LABEL), ("currency", CURRENCY)],
        rules: &[],
    },
    TypeContract {
        name: "PeerComparisonSnapshot",
        checks: &[
            ("asOf", DATE),
            ("subject", LABEL),
            ("metrics", items(1, PEER_METRICS)),
            ("companies", items(1, SERIES_PER_CHART)),
            ("values", ID_KEYS),
            ("source", NAMED),
        ],
        rules: &[
            UNIQUE_METRICS,
            UNIQUE_COMPANIES,
            Rule::ExactKeys {
                record: "values",
                ids: "metrics/*/id",
            },
            Rule::ExactKeys {
                record: "values/*",
                ids: "companies/*/code",
            },
            Rule::CompanyScale {
                single_currency: true,
            },
            Rule::MemberOf {
                value: "subject",
                of: "companies/*/code",
            },
        ],
    },
    TypeContract {
        name: "MetricTableCell",
        checks: &[("asOf", DATE)],
        rules: &[],
    },
    TypeContract {
        name: "MetricTableSnapshot",
        checks: &[
            ("asOf", DATE),
            ("metrics", items(1, TABLE_ROWS)),
            // One column holds the metric names.
            ("companies", items(1, TABLE_COLUMNS - 1)),
            ("cells", ID_KEYS),
            ("source", NAMED),
        ],
        rules: &[
            UNIQUE_METRICS,
            UNIQUE_COMPANIES,
            Rule::ExactKeys {
                record: "cells",
                ids: "metrics/*/id",
            },
            Rule::ExactKeys {
                record: "cells/*",
                ids: "companies/*/code",
            },
            Rule::CompanyScale {
                single_currency: false,
            },
            MISSING_REASONS,
        ],
    },
    TypeContract {
        name: "PriceChartSnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("points", items(2, SERIES_POINTS)),
            ("points/*/0", DATE),
            ("source", NAMED),
        ],
        rules: &[Rule::Ordered {
            items: "points",
            key: "0",
            order: Order::StrictlyAscending,
        }],
    },
    TypeContract {
        name: "PriceBar",
        checks: &[("date", DATE)],
        rules: &[],
    },
    TypeContract {
        name: "PriceTrendSnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("bars", items(1, SERIES_POINTS)),
            ("source", NAMED),
        ],
        rules: &[Rule::Ordered {
            items: "bars",
            key: "date",
            order: Order::StrictlyAscending,
        }],
    },
    TypeContract {
        name: "RelativeSeries",
        checks: &[("name", LABEL), ("values", items(0, SERIES_POINTS))],
        rules: &[],
    },
    TypeContract {
        name: "RelativeTrendSnapshot",
        checks: &[
            ("asOf", DATE),
            ("dates", items(2, SERIES_POINTS)),
            ("dates/*", DATE),
            ("series", items(1, RELATIVE_TREND_SERIES)),
            ("source", NAMED),
        ],
        rules: &[
            Rule::Ordered {
                items: "dates",
                key: "",
                order: Order::StrictlyAscending,
            },
            Rule::Aligned {
                items: "series/*/values",
                with: "dates",
                each: "date",
            },
            // Every series shares dates[0] as its zero point.
            Rule::PositiveFirst {
                items: "series/*/values",
            },
        ],
    },
    TypeContract {
        name: "FinancialPeriod",
        checks: &[("periodEnd", DATE)],
        rules: &[],
    },
    TypeContract {
        name: "FinancialTrendSnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("periods", items(1, SERIES_POINTS)),
            ("source", NAMED),
        ],
        rules: &[Rule::Ordered {
            items: "periods",
            key: "periodEnd",
            order: Order::Ascending,
        }],
    },
    TypeContract {
        name: "KpiChange",
        checks: &[("vs", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "Kpi",
        checks: &[("id", ID), ("label", NAMED)],
        rules: &[Rule::Requires {
            when: "change/unit",
            is: "pp",
            then: "kind",
            must: "percent",
        }],
    },
    TypeContract {
        name: "KpiSnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("items", items(KPIS_MIN, KPIS_MAX)),
            ("source", NAMED),
        ],
        rules: &[
            Rule::Unique {
                items: "items",
                key: &["id"],
            },
            Rule::Scale {
                kinds: "items/*/kind",
            },
            MISSING_REASONS,
        ],
    },
    TypeContract {
        name: "FigureChipSnapshot",
        checks: &[
            ("asOf", Check::Format(Format::DateOrDateTime)),
            ("label", NAMED),
            ("currency", CURRENCY),
            ("source", NAMED),
        ],
        rules: &[
            Rule::Scale { kinds: "kind" },
            Rule::Requires {
                when: "change/kind",
                is: "pp",
                then: "kind",
                must: "percent",
            },
        ],
    },
    TypeContract {
        name: "Sector",
        checks: &[("name", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "SectorMapSnapshot",
        checks: &[
            ("asOf", Check::Format(Format::DateOrDateTime)),
            ("currency", CURRENCY),
            ("sectors", items(1, SNAPSHOT_ROWS)),
            ("source", NAMED),
        ],
        rules: &[
            Rule::Unique {
                items: "sectors",
                key: &["name"],
            },
            MISSING_REASONS,
        ],
    },
    TypeContract {
        name: "SecurityNames",
        checks: &[("en", NAMED), ("zhHans", NAMED), ("zhHant", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "SecuritySummarySnapshot",
        checks: &[
            ("asOf", Check::Format(Format::DateOrDateTime)),
            ("symbol", ID),
            ("exchange", NAMED),
            ("market", NAMED),
            ("currency", CURRENCY),
            ("source", NAMED),
        ],
        rules: &[],
    },
    TypeContract {
        name: "StatementFlowNode",
        checks: &[("id", ID), ("label", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "StatementFlowLink",
        checks: &[("source", ID), ("target", ID), ("value", NOT_NEGATIVE)],
        rules: &[],
    },
    TypeContract {
        name: "StatementSankeySnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("nodes", items(1, SNAPSHOT_ROWS)),
            ("links", items(1, SNAPSHOT_ROWS)),
            ("source", NAMED),
        ],
        rules: &[
            Rule::Unique {
                items: "nodes",
                key: &["id"],
            },
            Rule::MemberOf {
                value: "links/*/source",
                of: "nodes/*/id",
            },
            Rule::MemberOf {
                value: "links/*/target",
                of: "nodes/*/id",
            },
            Rule::Flow { links: "links" },
        ],
    },
    TypeContract {
        name: "SensitivityMetric",
        checks: &[("label", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "SensitivityAxis",
        checks: &[
            ("label", NAMED),
            ("values", items(SENSITIVITY_AXIS_MIN, SENSITIVITY_AXIS_MAX)),
        ],
        rules: &[Rule::Unique {
            items: "values",
            key: &[],
        }],
    },
    TypeContract {
        name: "SensitivityReference",
        checks: &[("label", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "ValuationSensitivitySnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("values", items(0, SENSITIVITY_AXIS_MAX)),
            ("values/*", items(0, SENSITIVITY_AXIS_MAX)),
            ("source", NAMED),
        ],
        rules: &[
            Rule::Scale {
                kinds: "metric/kind",
            },
            Rule::Aligned {
                items: "values",
                with: "rows/values",
                each: "row",
            },
            Rule::Aligned {
                items: "values/*",
                with: "columns/values",
                each: "column",
            },
            Rule::IndexOf {
                index: "base/row",
                items: "rows/values",
            },
            Rule::IndexOf {
                index: "base/column",
                items: "columns/values",
            },
            MISSING_REASONS,
        ],
    },
    TypeContract {
        name: "WebFigureScale",
        checks: &[("cite", ID)],
        rules: &[],
    },
    TypeContract {
        name: "WebFigure",
        checks: &[
            ("row", NAMED),
            (
                "digits",
                Check::Chars {
                    min: 1,
                    max: IDENTIFIER_CHARS,
                },
            ),
            ("digits", DIGITS),
            ("cite", ID),
        ],
        rules: &[],
    },
    TypeContract {
        name: "WebQuote",
        checks: &[
            ("id", ID),
            ("sourceId", ID),
            (
                "text",
                Check::Chars {
                    min: 1,
                    max: WEB_QUOTE_CHARS,
                },
            ),
        ],
        rules: &[],
    },
    TypeContract {
        name: "WebSource",
        checks: &[
            ("id", ID),
            (
                "url",
                Check::Chars {
                    min: 1,
                    max: URL_CHARS,
                },
            ),
            ("url", Check::Format(Format::WebAddress)),
            ("site", NAMED),
            ("title", DETAIL),
            ("publishedAt", Check::Format(Format::DateOrDateTime)),
            ("capturedAt", TIMESTAMP),
            ("textHash", Check::Format(Format::Sha256)),
        ],
        rules: &[],
    },
    TypeContract {
        name: "WebSourcedSnapshot",
        checks: &[
            ("quotes", items(1, WEB_QUOTES)),
            ("sources", items(1, WEB_SOURCES)),
            ("citations/*", items(1, WEB_QUOTES)),
            ("citations/*/*", ID),
        ],
        rules: &[
            Rule::OneOf {
                members: &[
                    "kpiStrip",
                    "metricTable",
                    "statementChart",
                    "peerComparison",
                ],
            },
            // The view draws both as the data tool's own words, and no tool stands behind these figures.
            Rule::Absent {
                paths: &[
                    "kpiStrip/source",
                    "kpiStrip/missingReasons",
                    "metricTable/source",
                    "metricTable/missingReasons",
                    "statementChart/source",
                    "peerComparison/source",
                ],
            },
            Rule::PointerKeys {
                record: "figures",
                paths: WEB_FIGURES,
            },
            Rule::PointerKeys {
                record: "citations",
                paths: &[
                    "kpiStrip/asOf",
                    "kpiStrip/currency",
                    "metricTable/asOf",
                    "metricTable/companies/*/currency",
                    "metricTable/cells/*/*/asOf",
                    "statementChart/asOf",
                    "statementChart/currency",
                    "statementChart/periods/*/periodEnd",
                    "peerComparison/asOf",
                    "peerComparison/companies/*/currency",
                ],
            },
            Rule::Unique {
                items: "quotes",
                key: &["id"],
            },
            Rule::Unique {
                items: "sources",
                key: &["id"],
            },
            Rule::MemberOf {
                value: "quotes/*/sourceId",
                of: "sources/*/id",
            },
            Rule::MemberOf {
                value: "figures/*/cite",
                of: "quotes/*/id",
            },
            Rule::MemberOf {
                value: "figures/*/scale/cite",
                of: "quotes/*/id",
            },
            Rule::MemberOf {
                value: "citations/*/*",
                of: "quotes/*/id",
            },
        ],
    },
    TypeContract {
        name: "Subject",
        checks: &[("code", ID), ("name", NAMED)],
        rules: &[],
    },
    TypeContract {
        name: "FinanceProps",
        checks: &[("title", TITLE)],
        rules: &[],
    },
    TypeContract {
        name: "MetricCompareProps",
        checks: &[
            ("title", TITLE),
            ("metrics", items(COMPARE_METRICS_MIN, COMPARE_METRICS_MAX)),
            ("metrics/*", ID),
        ],
        rules: &[Rule::Unique {
            items: "metrics",
            key: &[],
        }],
    },
    TypeContract {
        name: "PriceTrendProps",
        checks: &[("title", TITLE)],
        rules: &[],
    },
    TypeContract {
        name: "Pair",
        checks: &[("expiry", DATE)],
        rules: &[Rule::OnlyWhen {
            fields: &["expiry"],
            when: "contract",
            is: &["future"],
        }],
    },
    TypeContract {
        name: "CryptoQuoteSnapshot",
        checks: &[
            ("asOf", TIMESTAMP),
            ("priceDigits", PRICE_DIGITS),
            ("baseDecimals", DECIMALS),
            ("nextFundingTime", TIMESTAMP),
        ],
        rules: &[Rule::OnlyWhen {
            fields: &[
                "mark",
                "index",
                "fundingRatePercent",
                "nextFundingTime",
                "openInterest",
            ],
            when: "pair/contract",
            is: &["perpetual", "future"],
        }],
    },
    TypeContract {
        name: "OrderBookSnapshot",
        checks: &[
            ("asOf", TIMESTAMP),
            ("priceDigits", PRICE_DIGITS),
            ("baseDecimals", DECIMALS),
            ("quoteDecimals", DECIMALS),
        ],
        rules: &[],
    },
    TypeContract {
        name: "LiquidationLevels",
        checks: &[("asOf", TIMESTAMP)],
        rules: &[],
    },
    TypeContract {
        name: "OpenPosition",
        checks: &[
            ("size", NOT_NEGATIVE),
            ("sizeDecimals", DECIMALS),
            ("priceSigDigits", PRICE_DIGITS),
        ],
        rules: &[],
    },
    TypeContract {
        name: "PositionSnapshot",
        checks: &[("asOf", DATE), ("settleDecimals", DECIMALS)],
        rules: &[],
    },
    TypeContract {
        name: "MarginSummarySnapshot",
        checks: &[("asOf", DATE), ("settleDecimals", DECIMALS)],
        rules: &[],
    },
    TypeContract {
        name: "PerformancePoint",
        checks: &[("date", DATE), ("accountValue", Check::Positive)],
        rules: &[],
    },
    TypeContract {
        name: "PerformanceSnapshot",
        checks: &[("asOf", DATE), ("settleDecimals", DECIMALS)],
        rules: &[Rule::Ordered {
            items: "points",
            key: "date",
            order: Order::StrictlyAscending,
        }],
    },
    TypeContract {
        name: "FundingPoint",
        checks: &[("time", TIMESTAMP)],
        rules: &[],
    },
    TypeContract {
        name: "FundingSnapshot",
        checks: &[
            ("asOf", TIMESTAMP),
            (
                "intervalHours",
                Check::Between(
                    FUNDING_INTERVAL_HOURS_MIN as f64,
                    FUNDING_INTERVAL_HOURS_MAX as f64,
                ),
            ),
            ("nextFundingTime", TIMESTAMP),
        ],
        rules: &[Rule::Ordered {
            items: "history",
            key: "time",
            order: Order::StrictlyAscending,
        }],
    },
    TypeContract {
        name: "SignalEntry",
        checks: &[
            (
                "strength",
                Check::Between(SIGNAL_STRENGTH_MIN as f64, SIGNAL_STRENGTH_MAX as f64),
            ),
            ("weight", NOT_NEGATIVE),
            ("firedAt", TIMESTAMP),
        ],
        rules: &[],
    },
    TypeContract {
        name: "SignalSnapshot",
        checks: &[("asOf", TIMESTAMP)],
        rules: &[],
    },
    TypeContract {
        name: "RegimeAsset",
        checks: &[("openInterest", NOT_NEGATIVE)],
        rules: &[],
    },
    TypeContract {
        name: "RegimeSnapshot",
        checks: &[("asOf", Check::Format(Format::DateOrDateTime))],
        rules: &[],
    },
    TypeContract {
        name: "TokenUnlockEntry",
        checks: &[("date", DATE), ("amount", NOT_NEGATIVE)],
        rules: &[],
    },
    TypeContract {
        name: "TokenSupplySnapshot",
        checks: &[("asOf", DATE), ("decimals", DECIMALS)],
        rules: &[Rule::Ordered {
            items: "unlocks",
            key: "date",
            order: Order::Ascending,
        }],
    },
    TypeContract {
        name: "VenueRate",
        checks: &[(
            "intervalHours",
            Check::Between(
                FUNDING_INTERVAL_HOURS_MIN as f64,
                FUNDING_INTERVAL_HOURS_MAX as f64,
            ),
        )],
        rules: &[],
    },
    TypeContract {
        name: "FundingMatrixSnapshot",
        checks: &[("asOf", TIMESTAMP)],
        rules: &[Rule::Aligned {
            items: "rows/*/rates",
            with: "venues",
            each: "venue",
        }],
    },
    TypeContract {
        name: "ChipDistributionSnapshot",
        checks: &[
            ("asOf", DATE),
            ("currency", CURRENCY),
            ("priceDigits", PRICE_DIGITS),
        ],
        rules: &[],
    },
    TypeContract {
        name: "KLineMarker",
        checks: &[("date", Check::Format(Format::DateOrDateTime))],
        rules: &[],
    },
];
