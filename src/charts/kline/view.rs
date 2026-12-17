//! A workbench's chart settings as JS sees them, the view command an agent sends, and reading saved settings back.

use nsh_core::JsonValue;
use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::prelude::{JsObject, PropEnum};

use super::{KLineChartType, KLineIndicatorSpec, KLinePriceScale, KLineStudy};
use crate::core::kline::command::Study;
use crate::core::kline::view::{self, Saved, SavedStudy, Settings, ViewCommand, ViewErrorCode};
use crate::core::kline::{ChartType, PriceScale};

impl KLineChartType {
    pub(crate) fn of(chart_type: ChartType) -> Self {
        match chart_type {
            ChartType::Candle => Self::Candle,
            ChartType::HollowCandle => Self::HollowCandle,
            ChartType::Ohlc => Self::Ohlc,
            ChartType::Line => Self::Line,
            ChartType::Area => Self::Area,
            ChartType::HeikinAshi => Self::HeikinAshi,
        }
    }
}

impl KLinePriceScale {
    pub(crate) fn of(scale: PriceScale) -> Self {
        match scale {
            PriceScale::Linear => Self::Linear,
            PriceScale::Log => Self::Log,
            PriceScale::Percent => Self::Percent,
        }
    }
}

/// What a K-line workbench keeps of its chart between visits: hand it to `KLine` (`chartType`, `priceScale`,
/// `volume`, `extremes`, `indicators`) and keep it, such as in local storage. `restoreKLineSettings` reads a saved copy back.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct KLineSettings {
    /// How the price pane draws the sessions (candlesticks by default).
    #[prop(default)]
    pub chart_type: KLineChartType,
    /// How the price axis is spaced (linear by default).
    #[prop(default)]
    pub price_scale: KLinePriceScale,
    /// Whether the volume pane shows (default true).
    #[prop(default = true)]
    pub volume: bool,
    /// Whether the highest and lowest prices on screen are labeled (default true).
    #[prop(default = true)]
    pub extremes: bool,
    /// The bar period, one of the app's periods; left out for the app's first.
    #[prop(skip_none)]
    pub period: Option<String>,
    /// The indicators, each once; left out for the moving averages.
    #[prop(skip_none)]
    pub indicators: Option<Vec<KLineIndicatorSpec>>,
}

impl Default for KLineSettings {
    fn default() -> Self {
        Self::of(&Settings::default())
    }
}

impl KLineSettings {
    pub(crate) fn core(&self) -> Settings {
        Settings {
            chart_type: self.chart_type.core(),
            price_scale: self.price_scale.core(),
            volume: self.volume,
            extremes: self.extremes,
            period: self.period.clone(),
            studies: match &self.indicators {
                Some(list) => list
                    .iter()
                    .map(|s| Study::new(s.name.name(), s.params.clone().unwrap_or_default()))
                    .collect(),
                None => view::default_studies(),
            },
        }
    }

    pub(crate) fn of(settings: &Settings) -> Self {
        Self {
            chart_type: KLineChartType::of(settings.chart_type),
            price_scale: KLinePriceScale::of(settings.price_scale),
            volume: settings.volume,
            extremes: settings.extremes,
            period: settings.period.clone(),
            indicators: Some(
                settings
                    .studies
                    .iter()
                    .map(|s| KLineIndicatorSpec {
                        name: KLineStudy::of(s.name),
                        params: (!s.params.is_empty()).then(|| s.params.clone()),
                    })
                    .collect(),
            ),
        }
    }
}

/// A command to `applyKLineViewCommand`: change how a K-line chart looks, or read it.
#[derive(Debug, Clone, PartialEq, JsObject)]
#[prop(tag = "op", exact)]
pub enum KLineViewCommand {
    /// Changes nothing; the result carries the settings and the periods.
    Get,
    /// Draws the sessions as `chartType`.
    SetChartType {
        /// The chart type.
        chart_type: KLineChartType,
    },
    /// Spaces the price axis by `priceScale`.
    SetPriceScale {
        /// The price scale.
        price_scale: KLinePriceScale,
    },
    /// Shows the bars of `period`, one of the app's periods.
    SetPeriod {
        /// The period, exactly as the app lists it.
        period: String,
    },
    /// Shows or hides the volume pane.
    SetVolume {
        /// Whether it shows.
        volume: bool,
    },
    /// Labels the highest and lowest prices on screen, or stops.
    SetExtremes {
        /// Whether they are labeled.
        extremes: bool,
    },
    /// Takes back the default chart type, scale, volume pane, labels and indicators; the period stays.
    Reset,
}

impl KLineViewCommand {
    fn core(self) -> ViewCommand {
        match self {
            Self::Get => ViewCommand::Get,
            Self::SetChartType { chart_type } => ViewCommand::SetChartType(chart_type.core()),
            Self::SetPriceScale { price_scale } => ViewCommand::SetPriceScale(price_scale.core()),
            Self::SetPeriod { period } => ViewCommand::SetPeriod(period),
            Self::SetVolume { volume } => ViewCommand::SetVolume(volume),
            Self::SetExtremes { extremes } => ViewCommand::SetExtremes(extremes),
            Self::Reset => ViewCommand::Reset,
        }
    }
}

/// `applyKLineViewCommand`'s command as given: one that does not parse becomes a `badCommand` result rather than a
/// thrown error, so that an agent reads what it got wrong.
#[derive(Debug, Clone, PartialEq)]
pub struct KLineViewCommandArg(pub(crate) Result<KLineViewCommand, String>);

impl JsValue for KLineViewCommandArg {
    fn ts_type(types: &mut TsTypes) -> String {
        KLineViewCommand::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(
            KLineViewCommand::from_js(value).map_err(|error| error.0),
        ))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &self.0 {
            Ok(command) => command.to_js(host),
            Err(error) => Err(PropError(error.clone())),
        }
    }
}

/// Why a view command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KLineViewErrorCode {
    /// The command object is not one the chart knows, names a chart type or scale it does not know, or is missing a
    /// field.
    #[default]
    BadCommand,
    /// The period is not one the app offers.
    UnknownPeriod,
}

/// A failed view command.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineViewError {
    /// Why it failed.
    pub code: KLineViewErrorCode,
    /// What went wrong, for a person or a model to read.
    pub message: String,
}

/// What `applyKLineViewCommand` gives back.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct KLineViewCommandResult {
    /// Whether the command applied.
    pub ok: bool,
    /// The new settings to keep and hand to the chart; unchanged when the command failed.
    pub settings: KLineSettings,
    /// For `get`: the periods the app offers.
    #[prop(skip_none)]
    pub periods: Option<Vec<String>>,
    /// Why the command failed.
    #[prop(skip_none)]
    pub error: Option<KLineViewError>,
}

pub(crate) fn apply_view_command(
    settings: &KLineSettings,
    command: Result<KLineViewCommand, String>,
    periods: &[String],
) -> KLineViewCommandResult {
    let fail = |code, message: String| KLineViewCommandResult {
        ok: false,
        settings: settings.clone(),
        periods: None,
        error: Some(KLineViewError { code, message }),
    };
    let command = match command {
        Ok(command) => command,
        Err(message) => return fail(KLineViewErrorCode::BadCommand, message),
    };
    let getting = command == KLineViewCommand::Get;
    match view::apply(&settings.core(), &command.core(), periods) {
        Ok(applied) => KLineViewCommandResult {
            ok: true,
            settings: KLineSettings::of(&applied),
            periods: getting.then(|| periods.to_vec()),
            error: None,
        },
        Err(e) => fail(
            match e.code {
                ViewErrorCode::BadCommand => KLineViewErrorCode::BadCommand,
                ViewErrorCode::UnknownPeriod => KLineViewErrorCode::UnknownPeriod,
            },
            e.message,
        ),
    }
}

/// A saved field `restoreKLineSettings` could not keep.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct KLineSettingsDropped {
    /// Which field: `chartType`, `priceScale`, `period` or `indicators`.
    pub field: String,
    /// Why.
    pub reason: String,
}

/// What `restoreKLineSettings` gives back.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct KLineSettingsRestored {
    /// The settings: each saved field the chart still accepts, and the default for the rest.
    pub settings: KLineSettings,
    /// The saved fields that took their default because the chart no longer accepts them.
    pub dropped: Vec<KLineSettingsDropped>,
}

pub(crate) fn restore_settings(saved: &JsonValue, periods: &[String]) -> KLineSettingsRestored {
    let text = |key: &str| saved.get(key).and_then(JsonValue::as_str).map(String::from);
    let numbers = |v: &JsonValue| -> Option<Vec<f64>> {
        v.as_array()?.iter().map(JsonValue::as_f64).collect()
    };
    let read = Saved {
        chart_type: text("chartType"),
        price_scale: text("priceScale"),
        volume: saved.get("volume").and_then(JsonValue::as_bool),
        extremes: saved.get("extremes").and_then(JsonValue::as_bool),
        period: text("period"),
        studies: saved
            .get("indicators")
            .and_then(JsonValue::as_array)
            .map(|list| {
                list.iter()
                    .map(|s| SavedStudy {
                        name: s.get("name").and_then(JsonValue::as_str).map(String::from),
                        params: match s.get("params") {
                            None | Some(JsonValue::Null) => Some(Vec::new()),
                            Some(p) => numbers(p),
                        },
                    })
                    .collect()
            }),
    };
    let (settings, dropped) = Settings::restore(&read, periods);
    KLineSettingsRestored {
        settings: KLineSettings::of(&settings),
        dropped: dropped
            .into_iter()
            .map(|d| KLineSettingsDropped {
                field: d.field.to_owned(),
                reason: d.reason,
            })
            .collect(),
    }
}
