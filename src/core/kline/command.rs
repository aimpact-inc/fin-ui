//! Commands that change which indicators a K-line chart draws, or read their values, as an app or an agent sends them.
//!
//! The state is the chart's own indicator list: each command takes the list and gives back the new one, so the app
//! keeps one source of truth, and an agent's change shows as soon as the app hands the list back to the chart.
//!
//! Commands check their parameters strictly. The chart itself is lenient: a bad period silently takes its default
//! there (see [`IndicatorName::expand`]). A caller that sends a command gets an error with a code instead, so that an
//! agent can see what it got wrong and try again.
//!
//! [`catalog`] describes every indicator and its parameters, and [`command_schema`] turns it into the JSON schema
//! of the command object, ready to hand to a model as a tool's input schema.

use super::{Bar, Indicator, IndicatorName, IndicatorOutput, compute};

/// Where an indicator draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyPane {
    /// Over the candles.
    Main,
    /// Over the volume bars.
    Volume,
    /// In a pane of its own under the price.
    Sub,
}

impl StudyPane {
    /// `main`, `volume` or `sub`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Volume => "volume",
            Self::Sub => "sub",
        }
    }
}

/// One parameter an indicator takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamSpec {
    /// What it is, such as `period` or `multiplier`.
    pub name: &'static str,
    /// Its value when left out.
    pub default: f64,
    /// The smallest value accepted.
    pub min: f64,
    /// The largest value accepted.
    pub max: f64,
    /// Whether it must be a whole number.
    pub integer: bool,
}

impl ParamSpec {
    /// Whether `value` is in range, and whole where it must be.
    pub fn accepts(&self, value: f64) -> bool {
        value.is_finite()
            && value >= self.min
            && value <= self.max
            && (!self.integer || value.fract() == 0.0)
    }
}

/// What an indicator is and which parameters it takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StudyInfo {
    /// The indicator.
    pub name: IndicatorName,
    /// What it shows, in a few words.
    pub title: &'static str,
    /// Where it draws.
    pub pane: StudyPane,
    /// Its parameters. When [`Self::repeats`] is set, the one entry describes each period of the list.
    pub params: &'static [ParamSpec],
    /// Whether the parameters are a list of periods, one line each (`MA 5, 10, 20`), rather than a fixed list.
    pub repeats: bool,
    /// Whether it reads volume.
    pub needs_volume: bool,
}

impl StudyInfo {
    /// The default parameters.
    pub const fn defaults(&self) -> &'static [f64] {
        self.name.default_params()
    }
}

/// The most periods a one-line-per-period indicator takes.
pub const MAX_PERIODS: usize = 8;

/// The longest period accepted, in bars.
pub const MAX_PERIOD: f64 = 10_000.0;

const fn period(name: &'static str, default: f64) -> ParamSpec {
    ParamSpec {
        name,
        default,
        min: 1.0,
        max: MAX_PERIOD,
        integer: true,
    }
}

const PERIOD: &[ParamSpec] = &[period("period", 0.0)];
const BOLL: &[ParamSpec] = &[
    period("period", 20.0),
    ParamSpec {
        name: "multiplier",
        default: 2.0,
        min: 0.1,
        max: 10.0,
        integer: false,
    },
];
const MACD: &[ParamSpec] = &[
    period("short", 12.0),
    period("long", 26.0),
    period("signal", 9.0),
];
const KDJ: &[ParamSpec] = &[
    period("period", 9.0),
    period("kPeriod", 3.0),
    period("dPeriod", 3.0),
];
const SMA: &[ParamSpec] = &[
    period("period", 12.0),
    ParamSpec {
        name: "weight",
        default: 2.0,
        min: 1.0,
        max: MAX_PERIOD,
        integer: false,
    },
];
const BBI: &[ParamSpec] = &[
    period("period1", 3.0),
    period("period2", 6.0),
    period("period3", 12.0),
    period("period4", 24.0),
];
const fn percent(name: &'static str, default: f64) -> ParamSpec {
    ParamSpec {
        name,
        default,
        min: 0.01,
        max: 100.0,
        integer: false,
    }
}
const SAR: &[ParamSpec] = &[
    percent("startPercent", 2.0),
    percent("stepPercent", 2.0),
    percent("maxPercent", 20.0),
];

const BRAR: &[ParamSpec] = &[period("period", 26.0)];
const CCI: &[ParamSpec] = &[period("period", 20.0)];
const DMI: &[ParamSpec] = &[period("period", 14.0), period("adxPeriod", 6.0)];
const CR: &[ParamSpec] = &[
    period("period", 26.0),
    period("ma1", 10.0),
    period("ma2", 20.0),
    period("ma3", 40.0),
    period("ma4", 60.0),
];
const PSY: &[ParamSpec] = &[period("period", 12.0), period("maPeriod", 6.0)];
const DMA: &[ParamSpec] = &[
    period("short", 10.0),
    period("long", 50.0),
    period("maPeriod", 10.0),
];
const TRIX: &[ParamSpec] = &[period("period", 12.0), period("maPeriod", 9.0)];
const OBV: &[ParamSpec] = &[period("maPeriod", 30.0)];
const VR: &[ParamSpec] = &[period("period", 26.0), period("maPeriod", 6.0)];
const MTM: &[ParamSpec] = &[period("period", 12.0), period("maPeriod", 6.0)];
const EMV: &[ParamSpec] = &[period("period", 14.0), period("maPeriod", 9.0)];
const AO: &[ParamSpec] = &[period("short", 5.0), period("long", 34.0)];
const ROC: &[ParamSpec] = &[period("period", 12.0), period("maPeriod", 6.0)];

/// Every indicator, in the order of [`IndicatorName::ALL`].
pub fn catalog() -> [StudyInfo; IndicatorName::ALL.len()] {
    IndicatorName::ALL.map(info)
}

/// What `name` is and which parameters it takes.
pub const fn info(name: IndicatorName) -> StudyInfo {
    let (title, pane, params, repeats): (_, _, &'static [ParamSpec], _) = match name {
        IndicatorName::Ma => (
            "Moving averages of the close",
            StudyPane::Main,
            PERIOD,
            true,
        ),
        IndicatorName::Ema => (
            "Exponential moving averages of the close",
            StudyPane::Main,
            PERIOD,
            true,
        ),
        IndicatorName::Sma => (
            "KLineChart's weighted moving average of the close",
            StudyPane::Main,
            SMA,
            false,
        ),
        IndicatorName::Boll => ("Bollinger bands", StudyPane::Main, BOLL, false),
        IndicatorName::Bbi => (
            "Bull and bear index: the mean of four moving averages",
            StudyPane::Main,
            BBI,
            false,
        ),
        IndicatorName::Sar => (
            "Parabolic stop and reverse, one dot per bar",
            StudyPane::Main,
            SAR,
            false,
        ),
        IndicatorName::Avp => (
            "Average price since the first bar, weighted by volume",
            StudyPane::Main,
            &[],
            false,
        ),
        IndicatorName::Macd => (
            "MACD: DIF, DEA and the histogram",
            StudyPane::Sub,
            MACD,
            false,
        ),
        IndicatorName::Rsi => ("Relative strength index", StudyPane::Sub, PERIOD, true),
        IndicatorName::Kdj => ("Stochastic KDJ", StudyPane::Sub, KDJ, false),
        IndicatorName::Bias => (
            "Bias: the gap of the close from its moving average, in percent",
            StudyPane::Sub,
            PERIOD,
            true,
        ),
        IndicatorName::Brar => (
            "BRAR: the BR and AR sentiment ratios",
            StudyPane::Sub,
            BRAR,
            false,
        ),
        IndicatorName::Cci => ("Commodity channel index", StudyPane::Sub, CCI, false),
        IndicatorName::Dmi => (
            "Directional movement: PDI, MDI, ADX and ADXR",
            StudyPane::Sub,
            DMI,
            false,
        ),
        IndicatorName::Cr => (
            "Energy ratio CR and four shifted averages of it",
            StudyPane::Sub,
            CR,
            false,
        ),
        IndicatorName::Psy => (
            "Psychological line: the share of rising bars",
            StudyPane::Sub,
            PSY,
            false,
        ),
        IndicatorName::Dma => (
            "The gap between two moving averages, and its average",
            StudyPane::Sub,
            DMA,
            false,
        ),
        IndicatorName::Trix => (
            "TRIX: the rate of change of a triple EMA",
            StudyPane::Sub,
            TRIX,
            false,
        ),
        IndicatorName::Obv => ("On-balance volume", StudyPane::Sub, OBV, false),
        IndicatorName::Vr => (
            "Volume ratio of rising to falling bars",
            StudyPane::Sub,
            VR,
            false,
        ),
        IndicatorName::Wr => ("Williams %R", StudyPane::Sub, PERIOD, true),
        IndicatorName::Mtm => (
            "Momentum: the close less the close some bars back",
            StudyPane::Sub,
            MTM,
            false,
        ),
        IndicatorName::Emv => ("Ease of movement", StudyPane::Sub, EMV, false),
        IndicatorName::Ao => (
            "Awesome oscillator, drawn as a histogram",
            StudyPane::Sub,
            AO,
            false,
        ),
        IndicatorName::Roc => ("Rate of change, in percent", StudyPane::Sub, ROC, false),
        IndicatorName::Pvt => ("Price and volume trend", StudyPane::Sub, &[], false),
        IndicatorName::VolMa => (
            "Moving averages of the volume",
            StudyPane::Volume,
            PERIOD,
            true,
        ),
    };
    StudyInfo {
        name,
        title,
        pane,
        params,
        repeats,
        needs_volume: matches!(
            name,
            IndicatorName::VolMa
                | IndicatorName::Avp
                | IndicatorName::Obv
                | IndicatorName::Vr
                | IndicatorName::Emv
        ),
    }
}

/// One indicator the chart draws, with its parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Study {
    /// Which indicator.
    pub name: IndicatorName,
    /// Its parameters; empty for the defaults.
    pub params: Vec<f64>,
}

impl Study {
    /// A study of `name` with `params`.
    pub fn new(name: IndicatorName, params: impl Into<Vec<f64>>) -> Self {
        Self {
            name,
            params: params.into(),
        }
    }
}

/// A change to the indicator list, or a question about it.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Changes nothing; for reading the list and the catalog.
    List,
    /// Shows `name`. Errors when it already shows.
    Add {
        /// Which indicator.
        name: IndicatorName,
        /// Its parameters; empty for the defaults.
        params: Vec<f64>,
    },
    /// Changes the parameters of `name`, which must show.
    Update {
        /// Which indicator.
        name: IndicatorName,
        /// The new parameters; empty for the defaults.
        params: Vec<f64>,
    },
    /// Stops showing `name`, which must show.
    Remove {
        /// Which indicator.
        name: IndicatorName,
    },
    /// Stops showing every indicator.
    Clear,
    /// Computes `name` over the bars, whether it shows or not, and changes nothing.
    Compute {
        /// Which indicator.
        name: IndicatorName,
        /// Its parameters. `None` takes those it shows with, or the defaults when it does not show.
        params: Option<Vec<f64>>,
        /// How many of the latest bars to return values for; all of them when `None`.
        last: Option<usize>,
    },
}

/// Why a command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// The command is not one the chart knows, names an indicator the chart does not know, or is missing a field.
    BadCommand,
    /// A parameter is missing, out of range, not a whole number, or there are too many.
    BadParams,
    /// The indicator already shows; update it instead.
    AlreadyShown,
    /// The indicator does not show.
    NotShown,
    /// There are no bars to compute over.
    NoBars,
    /// The indicator reads volume and no bar has any.
    NoVolume,
}

impl ErrorCode {
    /// The code in snake case, such as `bad_params`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BadCommand => "bad_command",
            Self::BadParams => "bad_params",
            Self::AlreadyShown => "already_shown",
            Self::NotShown => "not_shown",
            Self::NoBars => "no_bars",
            Self::NoVolume => "no_volume",
        }
    }
}

/// A failed command: a code to branch on and a sentence that says what to change.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandError {
    /// Why it failed.
    pub code: ErrorCode,
    /// What went wrong, for a person or a model to read.
    pub message: String,
}

impl CommandError {
    /// An error with `code` and `message`.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for CommandError {}

/// One computed line, aligned with the bars from [`Applied::from`].
#[derive(Debug, Clone, PartialEq)]
pub struct StudyLine {
    /// Its name as the legend writes it: `MA5`, `UP`, `DIF`, `K`, `VOL MA5`.
    pub label: String,
    /// One value per bar; `None` while the indicator warms up.
    pub values: Vec<Option<f64>>,
}

/// What a command gave back.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    /// The indicator list after the command.
    pub studies: Vec<Study>,
    /// The computed lines, for [`Command::Compute`]; empty otherwise.
    pub lines: Vec<StudyLine>,
    /// The index of the bar the lines' first value belongs to.
    pub from: usize,
}

/// Checks `params` for `name` and returns them as the chart should store them: the defaults for an empty list, and a
/// fixed list filled out with the defaults of the parameters left off its end.
///
/// # Errors
///
/// [`ErrorCode::BadParams`] for a value out of range or not a whole number where one is needed, a period listed twice,
/// more than [`MAX_PERIODS`] periods or more fixed parameters than the indicator takes, or a MACD whose short period is
/// not below its long one.
pub fn check_params(name: IndicatorName, params: &[f64]) -> Result<Vec<f64>, CommandError> {
    let info = info(name);
    if params.is_empty() {
        return Ok(info.defaults().to_vec());
    }
    let label = name.as_str();
    let check = |spec: &ParamSpec, v: f64| -> Result<f64, CommandError> {
        if !v.is_finite() || v < spec.min || v > spec.max || (spec.integer && v.fract() != 0.0) {
            let kind = if spec.integer {
                "a whole number"
            } else {
                "a number"
            };
            return Err(CommandError::new(
                ErrorCode::BadParams,
                format!(
                    "{label} {} must be {kind} from {} to {}, got {v}",
                    spec.name, spec.min, spec.max
                ),
            ));
        }
        Ok(v)
    };
    if info.repeats {
        if params.len() > MAX_PERIODS {
            return Err(CommandError::new(
                ErrorCode::BadParams,
                format!(
                    "{label} takes at most {MAX_PERIODS} periods, got {}",
                    params.len()
                ),
            ));
        }
        let mut out: Vec<f64> = Vec::with_capacity(params.len());
        for &v in params {
            let v = check(&info.params[0], v)?;
            if out.contains(&v) {
                return Err(CommandError::new(
                    ErrorCode::BadParams,
                    format!("{label} lists period {v} twice"),
                ));
            }
            out.push(v);
        }
        return Ok(out);
    }
    if params.len() > info.params.len() {
        let names: Vec<&str> = info.params.iter().map(|p| p.name).collect();
        return Err(CommandError::new(
            ErrorCode::BadParams,
            format!(
                "{label} takes {} parameters ({}), got {}",
                info.params.len(),
                names.join(", "),
                params.len()
            ),
        ));
    }
    let mut out = Vec::with_capacity(info.params.len());
    for (i, spec) in info.params.iter().enumerate() {
        out.push(match params.get(i) {
            Some(&v) => check(spec, v)?,
            None => spec.default,
        });
    }
    if name == IndicatorName::Macd && out[0] >= out[1] {
        return Err(CommandError::new(
            ErrorCode::BadParams,
            format!(
                "MACD short period must be below the long one, got {} and {}",
                out[0], out[1]
            ),
        ));
    }
    Ok(out)
}

/// The list with each indicator once: a later entry of a name already listed is dropped, as the chart draws one entry
/// per indicator.
pub fn normalize(studies: &[Study]) -> Vec<Study> {
    let mut out: Vec<Study> = Vec::with_capacity(studies.len());
    for s in studies {
        if !out.iter().any(|o| o.name == s.name) {
            out.push(s.clone());
        }
    }
    out
}

/// Applies `command` to the indicator list `studies` (first [`normalize`]d) over `bars`.
///
/// # Errors
///
/// A [`CommandError`] that says why; the list is then unchanged.
pub fn apply(studies: &[Study], command: &Command, bars: &[Bar]) -> Result<Applied, CommandError> {
    let mut studies = normalize(studies);
    let position =
        |studies: &[Study], name: IndicatorName| studies.iter().position(|s| s.name == name);
    let not_shown = |name: IndicatorName| {
        CommandError::new(
            ErrorCode::NotShown,
            format!("{} does not show; add it first", name.as_str()),
        )
    };
    let mut lines = Vec::new();
    let mut from = 0;
    match command {
        Command::List => {}
        Command::Clear => studies.clear(),
        Command::Add { name, params } => {
            if position(&studies, *name).is_some() {
                return Err(CommandError::new(
                    ErrorCode::AlreadyShown,
                    format!(
                        "{} already shows; update its parameters instead",
                        name.as_str()
                    ),
                ));
            }
            let params = check_params(*name, params)?;
            studies.push(Study::new(*name, params));
        }
        Command::Update { name, params } => {
            let i = position(&studies, *name).ok_or_else(|| not_shown(*name))?;
            studies[i].params = check_params(*name, params)?;
        }
        Command::Remove { name } => {
            let i = position(&studies, *name).ok_or_else(|| not_shown(*name))?;
            studies.remove(i);
        }
        Command::Compute { name, params, last } => {
            let params = match params {
                Some(p) => check_params(*name, p)?,
                None => match position(&studies, *name) {
                    Some(i) => check_params(*name, &studies[i].params)?,
                    None => name.default_params().to_vec(),
                },
            };
            if bars.is_empty() {
                return Err(CommandError::new(
                    ErrorCode::NoBars,
                    "there are no bars to compute over",
                ));
            }
            if info(*name).needs_volume && bars.iter().all(|b| b.volume.is_none()) {
                return Err(CommandError::new(
                    ErrorCode::NoVolume,
                    format!("{} reads volume and no bar has any", name.as_str()),
                ));
            }
            from = last.map_or(0, |n| bars.len().saturating_sub(n.max(1)));
            lines = compute_lines(bars, *name, &params)
                .into_iter()
                .map(|mut line| {
                    line.values.drain(..from);
                    line
                })
                .collect();
        }
    }
    Ok(Applied {
        studies,
        lines,
        from,
    })
}

/// Every line `name` with `params` draws over `bars`, named as the legend names them.
pub fn compute_lines(bars: &[Bar], name: IndicatorName, params: &[f64]) -> Vec<StudyLine> {
    let line = |label: String, values| StudyLine { label, values };
    let mut out = Vec::new();
    for indicator in name.expand(params) {
        match (indicator, compute(bars, indicator)) {
            (Indicator::Ma(n), IndicatorOutput::Line(v)) => out.push(line(format!("MA{n}"), v)),
            (Indicator::Ema(n), IndicatorOutput::Line(v)) => out.push(line(format!("EMA{n}"), v)),
            (Indicator::Rsi(n), IndicatorOutput::Line(v)) => out.push(line(format!("RSI{n}"), v)),
            (Indicator::VolMa(n), IndicatorOutput::Line(v)) => {
                out.push(line(format!("VOL MA{n}"), v));
            }
            (_, IndicatorOutput::Boll(b)) => out.extend([
                line("UP".into(), b.upper),
                line("MID".into(), b.middle),
                line("DN".into(), b.lower),
            ]),
            (_, IndicatorOutput::Macd(m)) => out.extend([
                line("DIF".into(), m.dif),
                line("DEA".into(), m.dea),
                line("MACD".into(), m.histogram),
            ]),
            (_, IndicatorOutput::Kdj(k)) => out.extend([
                line("K".into(), k.k),
                line("D".into(), k.d),
                line("J".into(), k.j),
            ]),
            (_, IndicatorOutput::Line(v)) => out.push(line(name.as_str().into(), v)),
            (Indicator::Study(spec), IndicatorOutput::Study(lines)) => {
                out.extend(
                    lines
                        .into_iter()
                        .enumerate()
                        .map(|(i, v)| line(spec.name().line_label(i, spec.period(i)), v)),
                );
            }
            (_, IndicatorOutput::Study(_)) => {}
        }
    }
    out
}

/// The command name for `name`, as the command object writes it: `ma`, `boll`, `vol`.
pub fn command_name(name: IndicatorName) -> String {
    name.as_str().to_ascii_lowercase()
}

/// The JSON schema of the command object `{ op, name?, params?, last? }`, built from [`catalog`], for an agent's tool
/// definition. It is one object rather than a union, as most tool APIs require; its descriptions say which fields each
/// operation needs.
pub fn command_schema() -> String {
    let names: Vec<String> = IndicatorName::ALL
        .into_iter()
        .map(|n| json_string(&command_name(n)))
        .collect();
    let mut params_doc = String::from(
        "The indicator's parameters. Leave out or [] for the defaults. Per indicator:",
    );
    for info in catalog() {
        params_doc.push_str(&format!(
            " {} ({}, {} pane{}): ",
            command_name(info.name),
            info.title,
            info.pane.as_str(),
            if info.needs_volume {
                ", needs volume"
            } else {
                ""
            },
        ));
        if info.repeats {
            let p = info.params[0];
            params_doc.push_str(&format!(
                "1 to {MAX_PERIODS} periods, one line each, whole numbers from {} to {}, default {};",
                p.min,
                p.max,
                list(info.defaults())
            ));
        } else {
            let specs: Vec<String> = info
                .params
                .iter()
                .map(|p| {
                    format!(
                        "{} {} to {}{} (default {})",
                        p.name,
                        p.min,
                        p.max,
                        if p.integer { ", whole" } else { "" },
                        p.default
                    )
                })
                .collect();
            params_doc.push_str(&format!(
                "[{}], trailing ones may be left off;",
                specs.join(", ")
            ));
        }
    }
    params_doc.push_str(" MACD's short period must be below its long one.");
    let ops = [
        (
            "list",
            "read the indicators the chart shows and the catalog",
        ),
        (
            "add",
            "show `name` with `params`; fails if it already shows",
        ),
        ("update", "change the `params` of `name`, which must show"),
        ("remove", "stop showing `name`"),
        ("clear", "stop showing every indicator"),
        (
            "compute",
            "read the values of `name` over the chart's bars without changing what shows; `params` defaults to those it shows with; `last` limits the values to the latest bars",
        ),
    ];
    let op_doc: Vec<String> = ops.iter().map(|(op, doc)| format!("{op}: {doc}")).collect();
    let op_enum: Vec<String> = ops.iter().map(|(op, _)| json_string(op)).collect();
    format!(
        concat!(
            "{{\n",
            "  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n",
            "  \"title\": \"KLineCommand\",\n",
            "  \"description\": {},\n",
            "  \"type\": \"object\",\n",
            "  \"properties\": {{\n",
            "    \"op\": {{ \"type\": \"string\", \"enum\": [{}], \"description\": {} }},\n",
            "    \"name\": {{ \"type\": \"string\", \"enum\": [{}], \"description\": {} }},\n",
            "    \"params\": {{ \"type\": \"array\", \"items\": {{ \"type\": \"number\" }}, \"maxItems\": {}, \"description\": {} }},\n",
            "    \"last\": {{ \"type\": \"integer\", \"minimum\": 1, \"description\": {} }}\n",
            "  }},\n",
            "  \"required\": [\"op\"],\n",
            "  \"additionalProperties\": false\n",
            "}}\n"
        ),
        json_string(
            "A change to the technical indicators a K-line chart shows, or a read of their values. Every op but list and clear needs `name`."
        ),
        op_enum.join(", "),
        json_string(&op_doc.join("; ")),
        names.join(", "),
        json_string("Which indicator."),
        MAX_PERIODS,
        json_string(&params_doc),
        json_string(
            "compute only: how many of the latest bars to return values for; all bars when left out."
        ),
    )
}

fn list(values: &[f64]) -> String {
    let v: Vec<String> = values.iter().map(f64::to_string).collect();
    v.join(", ")
}

pub(crate) fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bars(n: usize, volume: bool) -> Vec<Bar> {
        (0..n)
            .map(|i| {
                let close = 100.0 + (i as f64 * 0.7).sin() * 5.0 + i as f64 * 0.1;
                Bar {
                    date: format!("2026-01-{:02}", i % 28 + 1),
                    open: Some(close - 0.5),
                    high: Some(close + 1.0),
                    low: Some(close - 1.0),
                    close,
                    volume: volume.then_some(1000.0 + i as f64),
                }
            })
            .collect()
    }

    fn code(r: Result<Applied, CommandError>) -> ErrorCode {
        r.unwrap_err().code
    }

    #[test]
    fn check_params_defaults_fills_and_refuses() {
        assert_eq!(
            check_params(IndicatorName::Ma, &[]).unwrap(),
            [5.0, 10.0, 20.0, 60.0]
        );
        assert_eq!(
            check_params(IndicatorName::Boll, &[26.0]).unwrap(),
            [26.0, 2.0]
        );
        assert_eq!(
            check_params(IndicatorName::Kdj, &[14.0, 3.0]).unwrap(),
            [14.0, 3.0, 3.0]
        );
        let bad = |name, params: &[f64]| check_params(name, params).unwrap_err().code;
        assert_eq!(bad(IndicatorName::Ma, &[0.0]), ErrorCode::BadParams);
        assert_eq!(bad(IndicatorName::Ma, &[2.5]), ErrorCode::BadParams);
        assert_eq!(bad(IndicatorName::Ma, &[f64::NAN]), ErrorCode::BadParams);
        assert_eq!(bad(IndicatorName::Ma, &[5.0, 5.0]), ErrorCode::BadParams);
        assert_eq!(bad(IndicatorName::Ema, &[1.0; 9]), ErrorCode::BadParams);
        assert_eq!(bad(IndicatorName::Boll, &[20.0, 0.0]), ErrorCode::BadParams);
        assert_eq!(
            bad(IndicatorName::Boll, &[20.0, 2.0, 1.0]),
            ErrorCode::BadParams
        );
        assert_eq!(
            bad(IndicatorName::Macd, &[26.0, 12.0]),
            ErrorCode::BadParams
        );
        // A fractional multiplier is fine.
        assert_eq!(
            check_params(IndicatorName::Boll, &[20.0, 2.5]).unwrap(),
            [20.0, 2.5]
        );
        let message = check_params(IndicatorName::Rsi, &[0.0])
            .unwrap_err()
            .message;
        assert_eq!(
            message,
            "RSI period must be a whole number from 1 to 10000, got 0"
        );
    }

    #[test]
    fn checked_params_expand_to_what_they_say() {
        // Whatever passes the strict check, the lenient chart draws as given.
        for info in catalog() {
            let params = check_params(info.name, &[]).unwrap();
            assert_eq!(info.name.expand(&params), info.name.expand(&[]));
        }
        assert_eq!(
            IndicatorName::Boll.expand(&check_params(IndicatorName::Boll, &[30.0, 2.5]).unwrap()),
            [Indicator::Boll {
                period: 30,
                multiplier: 2.5
            }]
        );
    }

    #[test]
    fn add_update_remove_clear() {
        let b = bars(40, true);
        let ma = |p: &[f64]| Study::new(IndicatorName::Ma, p);
        let start = vec![ma(&[5.0])];
        let added = apply(
            &start,
            &Command::Add {
                name: IndicatorName::Macd,
                params: vec![],
            },
            &b,
        )
        .unwrap();
        assert_eq!(
            added.studies,
            [
                ma(&[5.0]),
                Study::new(IndicatorName::Macd, [12.0, 26.0, 9.0])
            ]
        );
        assert!(added.lines.is_empty());
        assert_eq!(
            code(apply(
                &added.studies,
                &Command::Add {
                    name: IndicatorName::Ma,
                    params: vec![]
                },
                &b
            )),
            ErrorCode::AlreadyShown
        );
        let updated = apply(
            &added.studies,
            &Command::Update {
                name: IndicatorName::Ma,
                params: vec![10.0, 30.0],
            },
            &b,
        )
        .unwrap();
        assert_eq!(updated.studies[0], ma(&[10.0, 30.0]));
        assert_eq!(
            code(apply(
                &updated.studies,
                &Command::Remove {
                    name: IndicatorName::Rsi
                },
                &b
            )),
            ErrorCode::NotShown
        );
        let removed = apply(
            &updated.studies,
            &Command::Remove {
                name: IndicatorName::Ma,
            },
            &b,
        )
        .unwrap();
        assert_eq!(
            removed.studies,
            [Study::new(IndicatorName::Macd, [12.0, 26.0, 9.0])]
        );
        assert!(
            apply(&removed.studies, &Command::Clear, &b)
                .unwrap()
                .studies
                .is_empty()
        );
        // A duplicate entry is dropped; the first one wins.
        let listed = apply(&[ma(&[5.0]), ma(&[20.0])], &Command::List, &b).unwrap();
        assert_eq!(listed.studies, [ma(&[5.0])]);
    }

    #[test]
    fn compute_reads_shown_params_and_trims_to_last() {
        let b = bars(40, true);
        let shown = [Study::new(IndicatorName::Rsi, [14.0])];
        let all = apply(
            &shown,
            &Command::Compute {
                name: IndicatorName::Rsi,
                params: None,
                last: None,
            },
            &b,
        )
        .unwrap();
        assert_eq!(all.studies, shown);
        assert_eq!(all.from, 0);
        assert_eq!(all.lines.len(), 1);
        assert_eq!(all.lines[0].label, "RSI14");
        assert_eq!(all.lines[0].values.len(), 40);
        assert_eq!(all.lines[0].values[13], None);
        assert!(all.lines[0].values[14].is_some());

        let tail = apply(
            &shown,
            &Command::Compute {
                name: IndicatorName::Boll,
                params: None,
                last: Some(5),
            },
            &b,
        )
        .unwrap();
        assert_eq!(tail.from, 35);
        let labels: Vec<&str> = tail.lines.iter().map(|l| l.label.as_str()).collect();
        assert_eq!(labels, ["UP", "MID", "DN"]);
        let full = compute_lines(&b, IndicatorName::Boll, &[20.0, 2.0]);
        assert_eq!(tail.lines[1].values, full[1].values[35..]);
        // More than there are: everything.
        let over = apply(
            &shown,
            &Command::Compute {
                name: IndicatorName::Ma,
                params: Some(vec![5.0]),
                last: Some(500),
            },
            &b,
        )
        .unwrap();
        assert_eq!((over.from, over.lines[0].values.len()), (0, 40));

        let compute = |name, bars: &[Bar]| {
            apply(
                &[],
                &Command::Compute {
                    name,
                    params: None,
                    last: None,
                },
                bars,
            )
        };
        assert_eq!(code(compute(IndicatorName::Ma, &[])), ErrorCode::NoBars);
        assert_eq!(
            code(compute(IndicatorName::VolMa, &bars(10, false))),
            ErrorCode::NoVolume
        );
        let labels: Vec<String> = compute_lines(&b, IndicatorName::Macd, &[])
            .into_iter()
            .chain(compute_lines(&b, IndicatorName::Kdj, &[]))
            .chain(compute_lines(&b, IndicatorName::VolMa, &[]))
            .map(|l| l.label)
            .collect();
        assert_eq!(
            labels,
            ["DIF", "DEA", "MACD", "K", "D", "J", "VOL MA5", "VOL MA10"]
        );
        assert_eq!(
            code(compute(IndicatorName::Avp, &bars(10, false))),
            ErrorCode::NoVolume
        );
        let labels: Vec<String> = [
            IndicatorName::Sma,
            IndicatorName::Bbi,
            IndicatorName::Sar,
            IndicatorName::Avp,
        ]
        .into_iter()
        .flat_map(|n| compute_lines(&b, n, &[]))
        .map(|l| l.label)
        .collect();
        assert_eq!(labels, ["SMA", "BBI", "SAR", "AVP"]);
        for name in [IndicatorName::Obv, IndicatorName::Vr, IndicatorName::Emv] {
            assert_eq!(code(compute(name, &bars(10, false))), ErrorCode::NoVolume);
        }
        let labels: Vec<String> = [
            (IndicatorName::Bias, &[6.0, 12.0][..]),
            (IndicatorName::Brar, &[]),
            (IndicatorName::Cr, &[]),
            (IndicatorName::Wr, &[14.0]),
            (IndicatorName::Ao, &[]),
            (IndicatorName::Pvt, &[]),
        ]
        .into_iter()
        .flat_map(|(n, p)| compute_lines(&b, n, p))
        .map(|l| l.label)
        .collect();
        assert_eq!(
            labels,
            [
                "BIAS6", "BIAS12", "BR", "AR", "CR", "MA1", "MA2", "MA3", "MA4", "WR14", "AO",
                "PVT"
            ]
        );
        assert_eq!(
            check_params(IndicatorName::Wr, &[6.0, 10.0, 14.0, 28.0]).unwrap(),
            [6.0, 10.0, 14.0, 28.0]
        );
        assert!(check_params(IndicatorName::Dmi, &[14.0, 0.5]).is_err());
        assert!(check_params(IndicatorName::Pvt, &[3.0]).is_err());
        assert!(check_params(IndicatorName::Avp, &[5.0]).is_err());
        assert_eq!(
            check_params(IndicatorName::Sar, &[1.5, 1.5, 15.0]).unwrap(),
            [1.5, 1.5, 15.0]
        );
    }

    #[test]
    fn catalog_defaults_pass_their_own_check() {
        for info in catalog() {
            assert_eq!(
                check_params(info.name, info.defaults()).unwrap(),
                info.defaults()
            );
            if !info.repeats {
                let defaults: Vec<f64> = info.params.iter().map(|p| p.default).collect();
                assert_eq!(defaults, info.defaults());
            }
        }
    }

    #[test]
    fn json_string_escapes() {
        assert_eq!(
            json_string("a \"b\" \\ \n\u{1}"),
            r#""a \"b\" \\ \n\u0001""#
        );
    }
}
