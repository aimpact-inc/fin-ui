//! A workbench's chart settings, and the commands that change how the chart looks as an app or an agent sends them.
//!
//! [`Settings`] is what a workbench keeps between visits: the chart type, the price scale, the volume pane, the
//! period and the indicators. [`Settings::restore`] reads a saved copy leniently: a field that is missing or that the
//! chart no longer accepts takes its default and the rest are kept, so one stale field never loses a reader's whole
//! setup.
//!
//! [`apply`] runs a [`ViewCommand`] strictly instead, like the indicator and drawing commands: a bad value is an
//! error with a code, so that an agent sees what it got wrong. [`command_schema`] is the command's JSON schema.

use super::command::{self, Study, json_string};
use super::{ChartType, IndicatorName, PriceScale};

/// Every chart type, in the order a menu lists them.
pub const CHART_TYPES: [ChartType; 6] = [
    ChartType::Candle,
    ChartType::HollowCandle,
    ChartType::Ohlc,
    ChartType::Line,
    ChartType::Area,
    ChartType::HeikinAshi,
];

/// Every price scale, in the order a menu lists them.
pub const PRICE_SCALES: [PriceScale; 3] =
    [PriceScale::Linear, PriceScale::Log, PriceScale::Percent];

/// The name a command and a saved setting write for `chart_type`: `candle`, `hollowCandle`, `ohlc`, `line`, `area`
/// or `heikinAshi`.
pub const fn chart_type_name(chart_type: ChartType) -> &'static str {
    match chart_type {
        ChartType::Candle => "candle",
        ChartType::HollowCandle => "hollowCandle",
        ChartType::Ohlc => "ohlc",
        ChartType::Line => "line",
        ChartType::Area => "area",
        ChartType::HeikinAshi => "heikinAshi",
    }
}

/// The chart type named `name` ([`chart_type_name`]); `None` for a name the chart does not know.
pub fn parse_chart_type(name: &str) -> Option<ChartType> {
    CHART_TYPES
        .into_iter()
        .find(|t| chart_type_name(*t) == name)
}

/// The name a command and a saved setting write for `scale`: `linear`, `log` or `percent`.
pub const fn price_scale_name(scale: PriceScale) -> &'static str {
    match scale {
        PriceScale::Linear => "linear",
        PriceScale::Log => "log",
        PriceScale::Percent => "percent",
    }
}

/// The price scale named `name` ([`price_scale_name`]); `None` for a name the chart does not know.
pub fn parse_price_scale(name: &str) -> Option<PriceScale> {
    PRICE_SCALES
        .into_iter()
        .find(|s| price_scale_name(*s) == name)
}

/// What a workbench keeps of its chart between visits.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// How the price pane draws the sessions.
    pub chart_type: ChartType,
    /// How the price axis is spaced.
    pub price_scale: PriceScale,
    /// Whether the volume pane shows.
    pub volume: bool,
    /// Whether the highest and lowest prices on screen are labeled.
    pub extremes: bool,
    /// The bar period, one of the app's periods, such as `1D`; `None` for the app's first.
    pub period: Option<String>,
    /// The indicators, each once, with their parameters.
    pub studies: Vec<Study>,
}

impl Default for Settings {
    /// Candlesticks on a linear scale with volume and the high and low labeled, the app's first period and the moving
    /// averages.
    fn default() -> Self {
        Self {
            chart_type: ChartType::default(),
            price_scale: PriceScale::default(),
            volume: true,
            extremes: true,
            period: None,
            studies: default_studies(),
        }
    }
}

/// The indicators a new chart shows: the moving averages at their default periods.
pub fn default_studies() -> Vec<Study> {
    vec![Study::new(IndicatorName::Ma, Vec::new())]
}

/// A saved indicator as read back, before it is checked.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SavedStudy {
    /// Its name, as saved.
    pub name: Option<String>,
    /// Its parameters, as saved: empty for the defaults, `None` when they were not a list of numbers.
    pub params: Option<Vec<f64>>,
}

/// Saved settings as read back, before they are checked: each field `None` when it was missing or of the wrong kind.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Saved {
    /// The chart type's name.
    pub chart_type: Option<String>,
    /// The price scale's name.
    pub price_scale: Option<String>,
    /// Whether the volume pane shows.
    pub volume: Option<bool>,
    /// Whether the highest and lowest prices on screen are labeled.
    pub extremes: Option<bool>,
    /// The period.
    pub period: Option<String>,
    /// The indicators; `None` when the list was missing or not a list.
    pub studies: Option<Vec<SavedStudy>>,
}

/// A saved field [`Settings::restore`] could not keep.
#[derive(Debug, Clone, PartialEq)]
pub struct Dropped {
    /// Which field: `chartType`, `priceScale`, `period` or `indicators`.
    pub field: &'static str,
    /// Why, for a person to read.
    pub reason: String,
}

impl Settings {
    /// The settings `saved` holds, each field checked on its own: one that is missing takes its default quietly, and
    /// one the chart no longer accepts takes its default and is listed in the second value. A `period` not among
    /// `periods` is dropped; with no `periods`, any period is kept. An indicator the chart does not know, one listed
    /// twice or one whose parameters are out of range is dropped and the others are kept.
    pub fn restore(saved: &Saved, periods: &[String]) -> (Self, Vec<Dropped>) {
        let mut out = Self::default();
        let mut dropped = Vec::new();
        if let Some(name) = &saved.chart_type {
            match parse_chart_type(name) {
                Some(t) => out.chart_type = t,
                None => dropped.push(Dropped {
                    field: "chartType",
                    reason: format!("unknown chart type {name:?}"),
                }),
            }
        }
        if let Some(name) = &saved.price_scale {
            match parse_price_scale(name) {
                Some(s) => out.price_scale = s,
                None => dropped.push(Dropped {
                    field: "priceScale",
                    reason: format!("unknown price scale {name:?}"),
                }),
            }
        }
        if let Some(volume) = saved.volume {
            out.volume = volume;
        }
        if let Some(extremes) = saved.extremes {
            out.extremes = extremes;
        }
        if let Some(period) = &saved.period {
            if periods.is_empty() || periods.contains(period) {
                out.period = Some(period.clone());
            } else {
                dropped.push(Dropped {
                    field: "period",
                    reason: format!("period {period:?} is not offered"),
                });
            }
        }
        if let Some(studies) = &saved.studies {
            out.studies.clear();
            for s in studies {
                let Some(name) = s.name.as_deref().and_then(IndicatorName::parse) else {
                    dropped.push(Dropped {
                        field: "indicators",
                        reason: format!("unknown indicator {:?}", s.name.as_deref().unwrap_or("")),
                    });
                    continue;
                };
                if out.studies.iter().any(|o| o.name == name) {
                    dropped.push(Dropped {
                        field: "indicators",
                        reason: format!("{} is listed twice", name.as_str()),
                    });
                    continue;
                }
                let Some(params) = s.params.clone() else {
                    dropped.push(Dropped {
                        field: "indicators",
                        reason: format!("{} parameters are not a list of numbers", name.as_str()),
                    });
                    continue;
                };
                match command::check_params(name, &params) {
                    // Keep "the defaults" as an empty list, as the chart writes it.
                    Ok(_) => out.studies.push(Study::new(name, params)),
                    Err(e) => dropped.push(Dropped {
                        field: "indicators",
                        reason: e.message,
                    }),
                }
            }
        }
        (out, dropped)
    }
}

/// A change to how the chart looks, or a read of it.
#[derive(Debug, Clone, PartialEq)]
pub enum ViewCommand {
    /// Changes nothing: for reading the settings, the periods, the chart types and the scales.
    Get,
    /// Draws the sessions as `chart_type`.
    SetChartType(ChartType),
    /// Spaces the price axis by `scale`.
    SetPriceScale(PriceScale),
    /// Shows the bars of `period`, one of the app's periods.
    SetPeriod(String),
    /// Shows or hides the volume pane.
    SetVolume(bool),
    /// Labels the highest and lowest prices on screen, or stops.
    SetExtremes(bool),
    /// Takes the default chart type, scale, volume pane, labels and indicators back, and keeps the period.
    Reset,
}

/// Why a view command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewErrorCode {
    /// The command is not one the chart knows, or names a chart type or scale it does not know.
    BadCommand,
    /// The period is not one the app offers.
    UnknownPeriod,
}

impl ViewErrorCode {
    /// The code in snake case.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BadCommand => "bad_command",
            Self::UnknownPeriod => "unknown_period",
        }
    }
}

/// A failed view command: a code to branch on and a sentence that says what to change.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewError {
    /// Why it failed.
    pub code: ViewErrorCode,
    /// What went wrong, for a person or a model to read.
    pub message: String,
}

/// Applies `command` to `settings`, with the app's `periods`.
///
/// # Errors
///
/// [`ViewErrorCode::UnknownPeriod`] for a period not in `periods` (any period passes when `periods` is empty); the
/// settings are then unchanged.
pub fn apply(
    settings: &Settings,
    command: &ViewCommand,
    periods: &[String],
) -> Result<Settings, ViewError> {
    let mut out = settings.clone();
    match command {
        ViewCommand::Get => {}
        ViewCommand::SetChartType(t) => out.chart_type = *t,
        ViewCommand::SetPriceScale(s) => out.price_scale = *s,
        ViewCommand::SetPeriod(p) => {
            if !periods.is_empty() && !periods.contains(p) {
                return Err(ViewError {
                    code: ViewErrorCode::UnknownPeriod,
                    message: format!(
                        "period {p:?} is not offered; the periods are {}",
                        periods.join(", ")
                    ),
                });
            }
            out.period = Some(p.clone());
        }
        ViewCommand::SetVolume(v) => out.volume = *v,
        ViewCommand::SetExtremes(on) => out.extremes = *on,
        ViewCommand::Reset => {
            out = Settings {
                period: settings.period.clone(),
                ..Settings::default()
            };
        }
    }
    Ok(out)
}

/// The JSON schema of the view command `{ op, chartType?, priceScale?, period?, volume?, extremes? }`, for an agent's tool
/// definition.
pub fn command_schema() -> String {
    let types: Vec<String> = CHART_TYPES
        .into_iter()
        .map(|t| json_string(chart_type_name(t)))
        .collect();
    let scales: Vec<String> = PRICE_SCALES
        .into_iter()
        .map(|s| json_string(price_scale_name(s)))
        .collect();
    let ops = [
        (
            "get",
            "read the chart type, price scale, volume pane, high and low labels, period and indicators, and the periods the app offers",
        ),
        ("setChartType", "draw the sessions as `chartType`"),
        ("setPriceScale", "space the price axis by `priceScale`"),
        (
            "setPeriod",
            "show the bars of `period`, one of the periods get lists",
        ),
        ("setVolume", "show (`volume` true) or hide the volume pane"),
        (
            "setExtremes",
            "label (`extremes` true) or stop labeling the highest and lowest prices on screen",
        ),
        (
            "reset",
            "take back the default chart type, scale, volume pane, labels and indicators; the period stays",
        ),
    ];
    let op_doc: Vec<String> = ops.iter().map(|(op, doc)| format!("{op}: {doc}")).collect();
    let op_enum: Vec<String> = ops.iter().map(|(op, _)| json_string(op)).collect();
    format!(
        concat!(
            "{{\n",
            "  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n",
            "  \"title\": \"KLineViewCommand\",\n",
            "  \"description\": {},\n",
            "  \"type\": \"object\",\n",
            "  \"properties\": {{\n",
            "    \"op\": {{ \"type\": \"string\", \"enum\": [{}], \"description\": {} }},\n",
            "    \"chartType\": {{ \"type\": \"string\", \"enum\": [{}], \"description\": {} }},\n",
            "    \"priceScale\": {{ \"type\": \"string\", \"enum\": [{}], \"description\": {} }},\n",
            "    \"period\": {{ \"type\": \"string\", \"description\": {} }},\n",
            "    \"volume\": {{ \"type\": \"boolean\", \"description\": {} }},\n",
            "    \"extremes\": {{ \"type\": \"boolean\", \"description\": {} }}\n",
            "  }},\n",
            "  \"required\": [\"op\"],\n",
            "  \"additionalProperties\": false\n",
            "}}\n"
        ),
        json_string(
            "A change to how a K-line chart looks, or a read of it. The indicators change through the indicator command and the drawings through the drawing command."
        ),
        op_enum.join(", "),
        json_string(&op_doc.join("; ")),
        types.join(", "),
        json_string(
            "setChartType only: candle (filled candlesticks), hollowCandle (a rising session's body outlined), ohlc (OHLC bars), line (a line through the closes), area (that line filled), heikinAshi (smoothed candlesticks; the readouts keep the real prices)."
        ),
        scales.join(", "),
        json_string(
            "setPriceScale only: linear, log (equal ratios take equal heights) or percent (the change from the first visible close)."
        ),
        json_string("setPeriod only: a period exactly as get lists it, such as 1D."),
        json_string("setVolume only."),
        json_string("setExtremes only."),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn periods() -> Vec<String> {
        ["1m", "5m", "1D"].map(String::from).to_vec()
    }

    #[test]
    fn names_round_trip() {
        for t in CHART_TYPES {
            assert_eq!(parse_chart_type(chart_type_name(t)), Some(t));
        }
        for s in PRICE_SCALES {
            assert_eq!(parse_price_scale(price_scale_name(s)), Some(s));
        }
        assert_eq!(parse_chart_type("Candle"), None);
    }

    #[test]
    fn restore_keeps_good_fields_and_drops_bad_ones() {
        let saved = Saved {
            chart_type: Some("area".into()),
            price_scale: Some("cubic".into()),
            volume: Some(false),
            extremes: Some(false),
            period: Some("2h".into()),
            studies: Some(vec![
                SavedStudy {
                    name: Some("macd".into()),
                    params: Some(vec![12.0, 26.0, 9.0]),
                },
                SavedStudy {
                    name: Some("ichimoku".into()),
                    params: Some(Vec::new()),
                },
                SavedStudy {
                    name: Some("RSI".into()),
                    params: Some(vec![0.5]),
                },
                SavedStudy {
                    name: Some("MACD".into()),
                    params: Some(Vec::new()),
                },
                SavedStudy {
                    name: Some("ema".into()),
                    params: None,
                },
                SavedStudy {
                    name: Some("boll".into()),
                    params: Some(Vec::new()),
                },
            ]),
        };
        let (s, dropped) = Settings::restore(&saved, &periods());
        assert_eq!(s.chart_type, ChartType::Area);
        assert_eq!(s.price_scale, PriceScale::Linear);
        assert!(!s.volume);
        assert!(!s.extremes);
        assert_eq!(s.period, None);
        assert_eq!(
            s.studies,
            vec![
                Study::new(IndicatorName::Macd, vec![12.0, 26.0, 9.0]),
                Study::new(IndicatorName::Boll, Vec::new()),
            ]
        );
        let fields: Vec<&str> = dropped.iter().map(|d| d.field).collect();
        assert_eq!(
            fields,
            [
                "priceScale",
                "period",
                "indicators",
                "indicators",
                "indicators",
                "indicators"
            ]
        );
    }

    #[test]
    fn restore_of_nothing_is_the_default() {
        let (s, dropped) = Settings::restore(&Saved::default(), &[]);
        assert_eq!(s, Settings::default());
        assert!(dropped.is_empty());
        let (s, _) = Settings::restore(
            &Saved {
                studies: Some(Vec::new()),
                period: Some("3W".into()),
                ..Saved::default()
            },
            &[],
        );
        assert!(s.studies.is_empty());
        assert_eq!(s.period.as_deref(), Some("3W"));
    }

    #[test]
    fn commands_change_one_thing() {
        let base = Settings::default();
        let s = apply(&base, &ViewCommand::SetChartType(ChartType::Ohlc), &[]).unwrap();
        assert_eq!(s.chart_type, ChartType::Ohlc);
        let s = apply(&s, &ViewCommand::SetPriceScale(PriceScale::Log), &[]).unwrap();
        assert_eq!(s.price_scale, PriceScale::Log);
        let s = apply(&s, &ViewCommand::SetVolume(false), &[]).unwrap();
        assert!(!s.volume);
        let s = apply(&s, &ViewCommand::SetExtremes(false), &[]).unwrap();
        assert!(!s.extremes);
        let s = apply(&s, &ViewCommand::SetPeriod("5m".into()), &periods()).unwrap();
        assert_eq!(s.period.as_deref(), Some("5m"));
        let err = apply(&s, &ViewCommand::SetPeriod("2h".into()), &periods()).unwrap_err();
        assert_eq!(err.code, ViewErrorCode::UnknownPeriod);
        assert!(err.message.contains("1m, 5m, 1D"));
        let r = apply(&s, &ViewCommand::Reset, &periods()).unwrap();
        assert_eq!(
            r,
            Settings {
                period: Some("5m".into()),
                ..Settings::default()
            }
        );
        assert_eq!(apply(&s, &ViewCommand::Get, &[]).unwrap(), s);
    }

    #[test]
    fn schema_lists_every_type_and_scale() {
        let schema = command_schema();
        for t in CHART_TYPES {
            assert!(schema.contains(&format!("\"{}\"", chart_type_name(t))));
        }
        assert!(schema.contains("\"setPeriod\""));
        assert!(schema.contains("\"percent\""));
    }
}
