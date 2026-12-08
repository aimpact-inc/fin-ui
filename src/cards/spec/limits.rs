//! Widget spec v1 limits. The Host enforces these when accepting widget data.

/// Argument size limit in bytes.
pub const ARGS_BYTES: usize = 32 * 1024;

/// Widget item size limit in bytes.
pub const ITEM_BYTES: usize = 64 * 1024;

/// Maximum widgets per turn.
pub const WIDGETS_PER_TURN: usize = 8;

/// Maximum revisions per widget.
pub const REVS_PER_WIDGET: usize = 100;

/// Maximum reports per turn.
pub const REPORTS_PER_TURN: usize = 1;

/// Maximum report patches per turn.
pub const REPORT_PATCHES_PER_TURN: usize = 4;

/// Maximum revisions per report.
pub const REVS_PER_REPORT: usize = 100;

/// Maximum number of validation issues reported.
pub const ISSUES: usize = 20;

/// Maximum container depth, counting the argument object.
pub const JSON_DEPTH: usize = 8;

/// Maximum blocks.
pub const BLOCKS: usize = 16;

/// Maximum tabs.
pub const TABS: usize = 6;

/// Maximum table rows.
pub const TABLE_ROWS: usize = 50;

/// Maximum table columns.
pub const TABLE_COLUMNS: usize = 8;

/// Maximum list items.
pub const LIST_ITEMS: usize = 50;

/// Maximum key value rows.
pub const KEY_VALUE_ROWS: usize = 30;

/// Maximum options.
pub const OPTIONS: usize = 12;

/// Maximum form fields.
pub const FORM_FIELDS: usize = 12;

/// Maximum badges.
pub const BADGES: usize = 12;

/// Maximum links.
pub const LINKS: usize = 12;

/// Minimum number of metric tiles.
pub const TILES_MIN: usize = 2;
/// Maximum number of metric tiles.
pub const TILES_MAX: usize = 4;

/// Maximum series points.
pub const SERIES_POINTS: usize = 250;

/// Maximum series per chart.
pub const SERIES_PER_CHART: usize = 5;

/// Maximum relative trend series.
pub const RELATIVE_TREND_SERIES: usize = 6;

/// Minimum number of requested metrics in a metric comparison.
pub const COMPARE_METRICS_MIN: usize = 2;
/// Maximum number of requested metrics in a metric comparison.
pub const COMPARE_METRICS_MAX: usize = 3;

/// Maximum statement metrics.
pub const STATEMENT_METRICS: usize = 30;

/// Maximum statement periods.
pub const STATEMENT_PERIODS: usize = 2;

/// Maximum peer metrics.
pub const PEER_METRICS: usize = 3;

/// Maximum snapshot rows.
pub const SNAPSHOT_ROWS: usize = 50;

/// Minimum number of KPIs.
pub const KPIS_MIN: usize = 2;
/// Maximum number of KPIs.
pub const KPIS_MAX: usize = 6;

/// Minimum number of values on a sensitivity axis.
pub const SENSITIVITY_AXIS_MIN: usize = 2;
/// Maximum number of values on a sensitivity axis.
pub const SENSITIVITY_AXIS_MAX: usize = 9;

/// Maximum label length.
pub const LABEL_CHARS: usize = 120;

/// Maximum cell text length.
pub const CELL_CHARS: usize = 200;

/// Maximum length of finance notes and terms.
pub const FINANCE_DETAIL_CHARS: usize = 240;

/// Maximum Markdown length.
pub const MARKDOWN_CHARS: usize = 4000;

/// Maximum action label length.
pub const ACTION_LABEL_CHARS: usize = 40;

/// Maximum identifier length.
pub const IDENTIFIER_CHARS: usize = 64;

/// Maximum URL length.
pub const URL_CHARS: usize = 2048;
