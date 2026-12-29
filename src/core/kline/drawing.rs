//! Drawings on the price pane (trend lines, channels, Fibonacci retracements, notes and the like), the commands that
//! change them, as an app or an agent sends them, and their geometry for a frame.
//!
//! A drawing's points are anchored to a bar's `date` and a price, not to screen positions, so a drawing stays on its
//! sessions through pans, zooms, new bars and older pages, and an agent can place one from the data it reads.
//!
//! As with [`super::command`], the state is the app's own list: each command takes the list and gives back the new
//! one. Commands check their input strictly and answer with an error code an agent can act on.

use super::{
    Bar, Point, axis::Session, layout::Rect, markers::marker_bar, scale::Scale, viewport::Viewport,
};

/// What a drawing is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DrawingKind {
    /// A segment between two points.
    #[default]
    TrendLine,
    /// A line from its first point through its second, on to the right edge.
    Ray,
    /// A line through two points, across the whole pane.
    ExtendedLine,
    /// A level across the whole pane at one price.
    HorizontalLine,
    /// A level from one session on to the right edge.
    HorizontalRay,
    /// A line down the pane at one session.
    VerticalLine,
    /// Two parallel lines: the first two points draw one, the third sets the other's distance.
    ParallelChannel,
    /// A box between two corners.
    Rectangle,
    /// Fibonacci retracement levels between two points: 100% at the first, 0% at the second.
    FibRetracement,
    /// The change in price and the number of bars between two points.
    PriceRange,
    /// A planned trade: its entry, its target and its stop, with the reward it seeks for each unit of risk. A target
    /// above the entry is a long, one below it a short.
    RiskReward,
    /// A note at one point.
    Text,
}

impl DrawingKind {
    /// Every kind, in the order tools list them.
    pub const ALL: [Self; 12] = [
        Self::TrendLine,
        Self::Ray,
        Self::ExtendedLine,
        Self::HorizontalLine,
        Self::HorizontalRay,
        Self::VerticalLine,
        Self::ParallelChannel,
        Self::Rectangle,
        Self::FibRetracement,
        Self::PriceRange,
        Self::RiskReward,
        Self::Text,
    ];

    /// The command name: `trendLine`, `fibRetracement`, …
    pub const fn name(self) -> &'static str {
        match self {
            Self::TrendLine => "trendLine",
            Self::Ray => "ray",
            Self::ExtendedLine => "extendedLine",
            Self::HorizontalLine => "horizontalLine",
            Self::HorizontalRay => "horizontalRay",
            Self::VerticalLine => "verticalLine",
            Self::ParallelChannel => "parallelChannel",
            Self::Rectangle => "rectangle",
            Self::FibRetracement => "fibRetracement",
            Self::PriceRange => "priceRange",
            Self::RiskReward => "riskReward",
            Self::Text => "text",
        }
    }

    /// The kind named `name`.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// What it draws, in a few words.
    pub const fn title(self) -> &'static str {
        match self {
            Self::TrendLine => "segment between two points",
            Self::Ray => "line from the first point through the second, extended right",
            Self::ExtendedLine => "line through two points, extended both ways",
            Self::HorizontalLine => "price level across the chart",
            Self::HorizontalRay => "price level from a session onward",
            Self::VerticalLine => "line at one session",
            Self::ParallelChannel => {
                "channel: points 1 and 2 draw one line, point 3 sets the parallel line"
            }
            Self::Rectangle => "box between two corners",
            Self::FibRetracement => "Fibonacci retracement: 100% at point 1, 0% at point 2",
            Self::PriceRange => "price change and bar count between two points",
            Self::RiskReward => {
                "planned trade: entry at point 1, target at point 2, stop at point 3, with its reward-to-risk ratio"
            }
            Self::Text => "note at a point, `text` required",
        }
    }

    /// How many points it takes.
    pub const fn points(self) -> usize {
        match self {
            Self::HorizontalLine | Self::HorizontalRay | Self::VerticalLine | Self::Text => 1,
            Self::ParallelChannel | Self::RiskReward => 3,
            _ => 2,
        }
    }

    /// Whether its points may leave out `date` (a level across the chart takes the last session's).
    pub const fn date_optional(self) -> bool {
        matches!(self, Self::HorizontalLine)
    }

    /// Whether its points may leave out `price` (a vertical line takes the session's close).
    pub const fn price_optional(self) -> bool {
        matches!(self, Self::VerticalLine)
    }
}

/// Fibonacci retracement levels, as shares of the move from the second point back to the first.
pub const FIB_LEVELS: [f64; 7] = [0.0, 0.236, 0.382, 0.5, 0.618, 0.786, 1.0];

/// The most drawings a chart keeps.
pub const MAX_DRAWINGS: usize = 200;

/// The color slots a drawing can take; the view maps each to one of its classes.
pub const COLOR_SLOTS: usize = 8;

/// The longest note or label, in characters.
pub const MAX_TEXT: usize = 200;

/// Who made a drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    /// The reader, with the drawing tools.
    #[default]
    User,
    /// An agent, through a command.
    Agent,
}

/// A point on the price pane: a session, by its bar's own `date`, and a price.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Anchor {
    /// The bar's date, exactly as the data writes it.
    pub date: String,
    /// The price.
    pub price: f64,
}

/// One drawing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Drawing {
    /// Its id, unique in its list (`d1`, `d2`, …).
    pub id: String,
    /// What it is.
    pub kind: DrawingKind,
    /// Its points, as many as [`DrawingKind::points`].
    pub points: Vec<Anchor>,
    /// A note's text, or a label beside any other drawing.
    pub text: Option<String>,
    /// Its color slot, `0..COLOR_SLOTS`.
    pub color: usize,
    /// A locked drawing cannot be moved, changed or removed until it is unlocked.
    pub locked: bool,
    /// Who made it.
    pub source: Source,
}

/// A point as a command gives it: either part may be left out where the kind allows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PointInput {
    /// The session: a bar's date. In a continuous series a UTC timestamp picks the bar whose interval holds it, and a
    /// bare `YYYY-MM-DD` the day's first bar.
    pub date: Option<String>,
    /// The price.
    pub price: Option<f64>,
}

/// A change to the drawings, or a read of them.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawingCommand {
    /// Read every drawing with its readings, and the kinds.
    List,
    /// Add a drawing; its id comes back.
    Add {
        /// What to draw.
        kind: DrawingKind,
        /// Its points.
        points: Vec<PointInput>,
        /// A note's text, or a label.
        text: Option<String>,
        /// Its color slot (default 0).
        color: Option<usize>,
    },
    /// Change a drawing: each part given replaces the old one.
    Update {
        /// Which drawing.
        id: String,
        /// New points.
        points: Option<Vec<PointInput>>,
        /// New text; an empty string removes a label.
        text: Option<String>,
        /// New color slot.
        color: Option<usize>,
        /// Lock or unlock it.
        locked: Option<bool>,
    },
    /// Remove a drawing.
    Remove {
        /// Which drawing.
        id: String,
    },
    /// Remove every unlocked drawing, or only those one source made.
    Clear {
        /// Whose drawings; every one when left out.
        source: Option<Source>,
    },
}

/// Why a command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingErrorCode {
    /// The command is not one this layer knows, or a field has the wrong type.
    BadCommand,
    /// The points are the wrong number, or a point lacks a part its kind needs, or a price is not a number.
    BadPoints,
    /// A point's date matches no bar.
    NoBar,
    /// The chart has no bars to anchor to.
    NoBars,
    /// No drawing has that id.
    NotFound,
    /// The drawing is locked.
    Locked,
    /// The text is too long, or a note has none.
    BadText,
    /// The color slot is out of range.
    BadColor,
    /// The chart already keeps [`MAX_DRAWINGS`] drawings.
    TooMany,
}

impl DrawingErrorCode {
    /// The code in snake case, such as `no_bar`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BadCommand => "bad_command",
            Self::BadPoints => "bad_points",
            Self::NoBar => "no_bar",
            Self::NoBars => "no_bars",
            Self::NotFound => "not_found",
            Self::Locked => "locked",
            Self::BadText => "bad_text",
            Self::BadColor => "bad_color",
            Self::TooMany => "too_many",
        }
    }
}

/// A failed command: its code and what went wrong, in a sentence an agent can act on.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingError {
    /// What kind of failure.
    pub code: DrawingErrorCode,
    /// What went wrong.
    pub message: String,
}

impl std::fmt::Display for DrawingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for DrawingError {}

fn fail(code: DrawingErrorCode, message: impl Into<String>) -> DrawingError {
    DrawingError {
        code,
        message: message.into(),
    }
}

/// One figure a drawing reads off the data, such as a trend line's price at the last bar.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// What it is: `atLast`, `upperAtLast`, `top`, `change`, `changePercent`, `bars`, or a Fibonacci level such as
    /// `0.618`.
    pub label: String,
    /// Its value.
    pub value: f64,
}

/// What a drawing reads off the data.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingReadings {
    /// Which drawing.
    pub id: String,
    /// Its figures.
    pub values: Vec<Reading>,
}

/// What a command did.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingApplied {
    /// The drawings to hand back to the chart.
    pub drawings: Vec<Drawing>,
    /// The id of the drawing added or changed.
    pub id: Option<String>,
    /// Each drawing's readings, for `list`.
    pub readings: Vec<DrawingReadings>,
}

/// Applies `command`, made by `source`, to `drawings` over `bars`, whose dates are keyed as `session` says.
///
/// # Errors
///
/// A [`DrawingError`] says what was wrong; `drawings` are not changed.
pub fn apply(
    drawings: &[Drawing],
    command: DrawingCommand,
    bars: &[Bar],
    session: Session,
    source: Source,
) -> Result<DrawingApplied, DrawingError> {
    let done = |drawings: Vec<Drawing>, id: Option<String>| DrawingApplied {
        drawings,
        id,
        readings: Vec::new(),
    };
    match command {
        DrawingCommand::List => Ok(DrawingApplied {
            readings: drawings
                .iter()
                .map(|d| readings(d, bars, session))
                .collect(),
            drawings: drawings.to_vec(),
            id: None,
        }),
        DrawingCommand::Add {
            kind,
            points,
            text,
            color,
        } => {
            if drawings.len() >= MAX_DRAWINGS {
                return Err(fail(
                    DrawingErrorCode::TooMany,
                    format!("the chart already keeps {MAX_DRAWINGS} drawings; remove some first"),
                ));
            }
            let points = anchors(kind, &points, bars, session)?;
            let text = check_text(kind, text)?;
            let color = check_color(color)?.unwrap_or(0);
            let id = next_id(drawings);
            let mut out = drawings.to_vec();
            out.push(Drawing {
                id: id.clone(),
                kind,
                points,
                text,
                color,
                locked: false,
                source,
            });
            Ok(done(out, Some(id)))
        }
        DrawingCommand::Update {
            id,
            points,
            text,
            color,
            locked,
        } => {
            let at = find(drawings, &id)?;
            let old = &drawings[at];
            let changes_shape = points.is_some() || text.is_some() || color.is_some();
            // Unlocking may come with other changes; anything else waits for an unlock.
            if old.locked && changes_shape && locked != Some(false) {
                return Err(locked_error(&id));
            }
            let mut new = old.clone();
            if let Some(points) = points {
                new.points = anchors(old.kind, &points, bars, session)?;
            }
            if let Some(text) = text {
                new.text = check_text(old.kind, (!text.is_empty()).then_some(text))?;
            }
            if let Some(color) = check_color(color)? {
                new.color = color;
            }
            if let Some(locked) = locked {
                new.locked = locked;
            }
            let mut out = drawings.to_vec();
            out[at] = new;
            Ok(done(out, Some(id)))
        }
        DrawingCommand::Remove { id } => {
            let at = find(drawings, &id)?;
            if drawings[at].locked {
                return Err(locked_error(&id));
            }
            let mut out = drawings.to_vec();
            out.remove(at);
            Ok(done(out, None))
        }
        DrawingCommand::Clear { source } => {
            let out = drawings
                .iter()
                .filter(|d| d.locked || source.is_some_and(|s| s != d.source))
                .cloned()
                .collect();
            Ok(done(out, None))
        }
    }
}

fn locked_error(id: &str) -> DrawingError {
    fail(
        DrawingErrorCode::Locked,
        format!("drawing {id} is locked; unlock it first with update and locked: false"),
    )
}

fn find(drawings: &[Drawing], id: &str) -> Result<usize, DrawingError> {
    drawings.iter().position(|d| d.id == id).ok_or_else(|| {
        let ids: Vec<&str> = drawings.iter().map(|d| d.id.as_str()).collect();
        fail(
            DrawingErrorCode::NotFound,
            if ids.is_empty() {
                format!("no drawing {id}; the chart has none")
            } else {
                format!("no drawing {id}; the chart has {}", ids.join(", "))
            },
        )
    })
}

/// The next id: one past the highest `d<n>` in use, so a removed id is not handed out again while later ones stay.
pub fn next_id(drawings: &[Drawing]) -> String {
    let top = drawings
        .iter()
        .filter_map(|d| d.id.strip_prefix('d')?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("d{}", top + 1)
}

fn check_color(color: Option<usize>) -> Result<Option<usize>, DrawingError> {
    match color {
        Some(c) if c >= COLOR_SLOTS => Err(fail(
            DrawingErrorCode::BadColor,
            format!("color is a slot from 0 to {}", COLOR_SLOTS - 1),
        )),
        other => Ok(other),
    }
}

fn check_text(kind: DrawingKind, text: Option<String>) -> Result<Option<String>, DrawingError> {
    let text = text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
    match &text {
        None if kind == DrawingKind::Text => Err(fail(
            DrawingErrorCode::BadText,
            "a text drawing needs `text`",
        )),
        Some(t) if t.chars().count() > MAX_TEXT => Err(fail(
            DrawingErrorCode::BadText,
            format!("text is at most {MAX_TEXT} characters"),
        )),
        _ => Ok(text),
    }
}

/// The anchors of `kind`'s `points` over `bars`, each date resolved to its bar's own date.
fn anchors(
    kind: DrawingKind,
    points: &[PointInput],
    bars: &[Bar],
    session: Session,
) -> Result<Vec<Anchor>, DrawingError> {
    let Some(last) = bars.last() else {
        return Err(fail(
            DrawingErrorCode::NoBars,
            "the chart has no bars to anchor to",
        ));
    };
    if points.len() != kind.points() {
        return Err(fail(
            DrawingErrorCode::BadPoints,
            format!(
                "{} takes {} point{}, got {}",
                kind.name(),
                kind.points(),
                if kind.points() == 1 { "" } else { "s" },
                points.len()
            ),
        ));
    }
    let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
    let anchors: Vec<Anchor> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let n = i + 1;
            let index = match &p.date {
                Some(date) => marker_bar(&dates, date, session).ok_or_else(|| {
                    fail(
                        DrawingErrorCode::NoBar,
                        format!(
                            "point {n}: no bar on {date}; the bars run from {} to {}",
                            dates[0], last.date
                        ),
                    )
                })?,
                None if kind.date_optional() => bars.len() - 1,
                None => {
                    return Err(fail(
                        DrawingErrorCode::BadPoints,
                        format!("point {n}: {} needs a date", kind.name()),
                    ));
                }
            };
            let price = match p.price {
                Some(price) if price.is_finite() => price,
                Some(_) => {
                    return Err(fail(
                        DrawingErrorCode::BadPoints,
                        format!("point {n}: price must be a finite number"),
                    ));
                }
                None if kind.price_optional() => bars[index].close,
                None => {
                    return Err(fail(
                        DrawingErrorCode::BadPoints,
                        format!("point {n}: {} needs a price", kind.name()),
                    ));
                }
            };
            Ok(Anchor {
                date: bars[index].date.clone(),
                price,
            })
        })
        .collect::<Result<_, _>>()?;
    if let (DrawingKind::RiskReward, [entry, target, stop]) = (kind, anchors.as_slice())
        && reward_to_risk(entry.price, target.price, stop.price).is_none()
    {
        return Err(fail(
            DrawingErrorCode::BadPoints,
            "riskReward needs its target (point 2) and its stop (point 3) on opposite sides of its entry (point 1)",
        ));
    }
    Ok(anchors)
}

/// A point in bar-index and price space.
#[derive(Debug, Clone, Copy, PartialEq)]
struct At {
    index: f64,
    price: f64,
}

fn resolve(drawing: &Drawing, dates: &[&str], session: Session) -> Option<Vec<At>> {
    drawing
        .points
        .iter()
        .map(|a| {
            Some(At {
                index: marker_bar(dates, &a.date, session)? as f64,
                price: a.price,
            })
        })
        .collect()
}

/// The price on the line through `a` and `b` at bar `index`; `None` for a vertical line.
fn price_on(a: At, b: At, index: f64) -> Option<f64> {
    let run = b.index - a.index;
    (run != 0.0).then(|| a.price + (b.price - a.price) * (index - a.index) / run)
}

/// The price levels of a Fibonacci retracement from `a` (100%) to `b` (0%), with their levels.
fn fib_levels(a: At, b: At) -> impl Iterator<Item = (f64, f64)> {
    FIB_LEVELS
        .into_iter()
        .map(move |level| (level, b.price + (a.price - b.price) * level))
}

/// What a trade from `entry` seeks to make at `target` for each unit it risks at `stop`; `None` unless they lie on
/// opposite sides of the entry.
fn reward_to_risk(entry: f64, target: f64, stop: f64) -> Option<f64> {
    let ratio = (target - entry) / (entry - stop);
    (ratio.is_finite() && ratio > 0.0).then_some(ratio)
}

/// The change from `from` to `to` in percent of `from`'s size; `None` from zero.
fn percent_from(from: f64, to: f64) -> Option<f64> {
    (from != 0.0).then(|| (to - from) / from.abs() * 100.0)
}

/// The other line of a channel through `a` and `b`, shifted to pass through `c`.
fn channel_offset(a: At, b: At, c: At) -> f64 {
    price_on(a, b, c.index).map_or(c.price - a.price, |on| c.price - on)
}

/// What `drawing` reads off `bars`: a line's price at the last bar (where the line reaches it), a box's edges, a
/// range's change, a retracement's levels. A drawing whose dates no longer match a bar reads nothing.
pub fn readings(drawing: &Drawing, bars: &[Bar], session: Session) -> DrawingReadings {
    let dates: Vec<&str> = bars.iter().map(|b| b.date.as_str()).collect();
    let mut values = Vec::new();
    let mut push = |label: &str, value: f64| {
        values.push(Reading {
            label: label.to_owned(),
            value,
        })
    };
    if let (Some(at), Some(last)) = (
        resolve(drawing, &dates, session),
        dates.len().checked_sub(1),
    ) {
        let last = last as f64;
        match (drawing.kind, at.as_slice()) {
            (DrawingKind::TrendLine, [a, b]) => {
                if (a.index.min(b.index)..=a.index.max(b.index)).contains(&last)
                    && let Some(p) = price_on(*a, *b, last)
                {
                    push("atLast", p);
                }
            }
            (DrawingKind::Ray, [a, b]) => {
                let ahead = (b.index - a.index) * (last - a.index) >= 0.0;
                if ahead && let Some(p) = price_on(*a, *b, last) {
                    push("atLast", p);
                }
            }
            (DrawingKind::ExtendedLine, [a, b]) => {
                if let Some(p) = price_on(*a, *b, last) {
                    push("atLast", p);
                }
            }
            (DrawingKind::HorizontalLine | DrawingKind::HorizontalRay, [a]) => {
                push("price", a.price)
            }
            (DrawingKind::VerticalLine | DrawingKind::Text, [a]) => push("price", a.price),
            (DrawingKind::ParallelChannel, [a, b, c]) => {
                let shift = channel_offset(*a, *b, *c);
                if let Some(p) = price_on(*a, *b, last) {
                    let (one, two) = (p, p + shift);
                    push("upperAtLast", one.max(two));
                    push("lowerAtLast", one.min(two));
                }
            }
            (DrawingKind::Rectangle, [a, b]) => {
                push("top", a.price.max(b.price));
                push("bottom", a.price.min(b.price));
            }
            (DrawingKind::PriceRange, [a, b]) => {
                push("change", b.price - a.price);
                if a.price != 0.0 {
                    push("changePercent", (b.price / a.price - 1.0) * 100.0);
                }
                push("bars", b.index - a.index);
            }
            (DrawingKind::RiskReward, [entry, target, stop]) => {
                push("entry", entry.price);
                push("target", target.price);
                push("stop", stop.price);
                for (label, to) in [("targetPercent", target), ("stopPercent", stop)] {
                    if let Some(change) = percent_from(entry.price, to.price) {
                        push(label, change);
                    }
                }
                if let Some(ratio) = reward_to_risk(entry.price, target.price, stop.price) {
                    push("rewardToRisk", ratio);
                }
            }
            (DrawingKind::FibRetracement, [a, b]) => {
                for (level, price) in fib_levels(*a, *b) {
                    push(&format!("{level}"), price);
                }
            }
            _ => {}
        }
    }
    DrawingReadings {
        id: drawing.id.clone(),
        values,
    }
}

/// The JSON schema of a drawing command, for an agent's tool definition: the operations, the kinds with how many
/// points each takes, and the fields.
#[must_use]
pub fn command_schema() -> String {
    use super::command::json_string;
    let kinds: Vec<String> = DrawingKind::ALL
        .into_iter()
        .map(|k| json_string(k.name()))
        .collect();
    let mut kind_doc = String::from("What to draw, and the points it takes:");
    for k in DrawingKind::ALL {
        kind_doc.push_str(&format!(
            " {} ({}, {} point{}{});",
            k.name(),
            k.title(),
            k.points(),
            if k.points() == 1 { "" } else { "s" },
            if k.date_optional() {
                ", date optional"
            } else if k.price_optional() {
                ", price optional"
            } else {
                ""
            },
        ));
    }
    kind_doc.push_str(
        " fibRetracement draws 100% at its first point and 0% at its second; parallelChannel's third point sets the second line's distance; riskReward's target and stop lie on opposite sides of its entry, and its dates set how far it reaches.",
    );
    let ops = [
        (
            "list",
            "read every drawing with its readings, such as where a trend line reaches the last bar or a range's change",
        ),
        (
            "add",
            "draw `kind` at `points`, with `text` and `color`; the new drawing's id comes back",
        ),
        (
            "update",
            "change drawing `id`: the given `points`, `text` (\"\" removes it), `color` or `locked` replace the old ones; a locked drawing changes only when `locked` is false",
        ),
        ("remove", "remove drawing `id`, which must not be locked"),
        (
            "clear",
            "remove every unlocked drawing, or only those `source` made",
        ),
    ];
    let op_doc: Vec<String> = ops.iter().map(|(op, doc)| format!("{op}: {doc}")).collect();
    let op_enum: Vec<String> = ops.iter().map(|(op, _)| json_string(op)).collect();
    format!(
        concat!(
            "{{\n",
            "  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n",
            "  \"title\": \"KLineDrawingCommand\",\n",
            "  \"description\": {},\n",
            "  \"type\": \"object\",\n",
            "  \"properties\": {{\n",
            "    \"op\": {{ \"type\": \"string\", \"enum\": [{}], \"description\": {} }},\n",
            "    \"kind\": {{ \"type\": \"string\", \"enum\": [{}], \"description\": {} }},\n",
            "    \"id\": {{ \"type\": \"string\", \"description\": {} }},\n",
            "    \"points\": {{\n",
            "      \"type\": \"array\",\n",
            "      \"minItems\": 1,\n",
            "      \"maxItems\": 3,\n",
            "      \"items\": {{\n",
            "        \"type\": \"object\",\n",
            "        \"properties\": {{\n",
            "          \"date\": {{ \"type\": \"string\", \"description\": {} }},\n",
            "          \"price\": {{ \"type\": \"number\", \"description\": {} }}\n",
            "        }},\n",
            "        \"additionalProperties\": false\n",
            "      }},\n",
            "      \"description\": {}\n",
            "    }},\n",
            "    \"text\": {{ \"type\": \"string\", \"maxLength\": {}, \"description\": {} }},\n",
            "    \"color\": {{ \"type\": \"integer\", \"minimum\": 0, \"maximum\": {}, \"description\": {} }},\n",
            "    \"locked\": {{ \"type\": \"boolean\", \"description\": {} }},\n",
            "    \"source\": {{ \"type\": \"string\", \"enum\": [\"user\", \"agent\"], \"description\": {} }}\n",
            "  }},\n",
            "  \"required\": [\"op\"],\n",
            "  \"additionalProperties\": false\n",
            "}}\n"
        ),
        json_string(&format!(
            "A change to the drawings on a K-line chart's price pane, or a read of them. add needs `kind` and `points`; update and remove need `id`. A chart holds at most {MAX_DRAWINGS} drawings."
        )),
        op_enum.join(", "),
        json_string(&op_doc.join("; ")),
        kinds.join(", "),
        json_string(&kind_doc),
        json_string("Which drawing, as list or add gave it, such as d3."),
        json_string(
            "A bar's date exactly as the chart's data writes it; a time between bars of a continuous market takes the bar it falls in."
        ),
        json_string("The price."),
        json_string("The drawing's points, in order."),
        MAX_TEXT,
        json_string("A text drawing's words, or a label by any other drawing's first point."),
        COLOR_SLOTS - 1,
        json_string("Which of the chart's drawing colors (default 0)."),
        json_string("update only: lock or unlock the drawing."),
        json_string("clear only: remove only the drawings the reader (user) or an agent made."),
    )
}

/// Where a label sits against its point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelAlign {
    /// Its left edge at the point, just above it.
    Left,
    /// Its right edge at the point, just above it.
    Right,
    /// Centered on the point.
    Center,
}

/// One thing to paint for a drawing.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// A straight stroke.
    Line {
        /// One end.
        from: Point,
        /// The other end.
        to: Point,
        /// Dashed, such as a channel's middle.
        dashed: bool,
    },
    /// A faint fill.
    Fill {
        /// The polygon's corners.
        points: Vec<Point>,
    },
    /// The faint fill of a planned trade's gain or loss, in the chart's rise or fall color.
    Zone {
        /// The polygon's corners.
        points: Vec<Point>,
        /// The gain, up to the target; else the loss, down to the stop.
        gain: bool,
    },
    /// A label.
    Label {
        /// Where it sits.
        at: Point,
        /// What it says.
        text: String,
        /// How it sits against `at`.
        align: LabelAlign,
    },
}

/// A drawing's shapes for one frame, in points from the chart's top-left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingGeometry {
    /// Which drawing.
    pub id: String,
    /// Its color slot.
    pub color: usize,
    /// What to paint.
    pub shapes: Vec<Shape>,
    /// Its points on screen, where its handles sit.
    pub handles: Vec<Point>,
}

/// Where the drawings land: the bars' dates and how the frame maps them and prices to points.
#[derive(Debug, Clone, Copy)]
pub struct Placement<'a> {
    /// The bars' dates, oldest first.
    pub dates: &'a [&'a str],
    /// How they are keyed in time.
    pub session: Session,
    /// The frame's viewport.
    pub viewport: &'a Viewport,
    /// The price pane's rectangle.
    pub pane: Rect,
    /// The price pane's scale.
    pub scale: &'a Scale,
}

impl Placement<'_> {
    fn point(&self, at: At) -> Point {
        let spacing = self.viewport.spacing as f64;
        let x = self.pane.x as f64 + self.pane.width as f64
            - (self.viewport.right - at.index) * spacing;
        Point {
            x: x as f32,
            y: self.scale.value_to_y(at.price),
        }
    }

    fn index_at(&self, x: f32) -> f64 {
        self.viewport.x_to_index(x - self.pane.x, self.pane.width)
    }

    /// The anchor under `at`: the nearest bar's date, kept within the bars, and the price at its height.
    #[must_use]
    pub fn anchor_at(&self, at: Point) -> Option<Anchor> {
        let last = self.dates.len().checked_sub(1)?;
        let index = self.index_at(at.x).round().clamp(0.0, last as f64) as usize;
        let price = self.scale.y_to_value(at.y);
        price.is_finite().then(|| Anchor {
            date: self.dates[index].to_owned(),
            price,
        })
    }

    /// The bar `date` keys to.
    #[must_use]
    pub fn index_of(&self, date: &str) -> Option<usize> {
        marker_bar(self.dates, date, self.session)
    }

    /// How many bars apart `from` and `to` are across the pane.
    #[must_use]
    pub fn bar_offset(&self, from: Point, to: Point) -> f64 {
        self.index_at(to.x) - self.index_at(from.x)
    }

    /// `price` moved `dy` points on screen.
    #[must_use]
    pub fn price_shifted(&self, price: f64, dy: f32) -> f64 {
        let moved = self.scale.y_to_value(self.scale.value_to_y(price) + dy);
        if moved.is_finite() { moved } else { price }
    }

    /// The points where the line through `a` and `b` meets the pane's left and right edges, or its top and bottom
    /// when it is vertical; without `backward`, only the part from `a` on through `b`.
    fn extended(&self, a: At, b: At, backward: bool) -> (Point, Point) {
        let (pa, pb) = (self.point(a), self.point(b));
        if (pb.x - pa.x).abs() < f32::EPSILON {
            let down = pb.y >= pa.y;
            let edge = |toward_bottom: bool| Point {
                x: pa.x,
                y: if toward_bottom {
                    self.pane.bottom()
                } else {
                    self.pane.y
                },
            };
            return if backward {
                (edge(!down), edge(down))
            } else {
                (pa, edge(down))
            };
        }
        let at_x = |x: f32| {
            let index = self.index_at(x);
            Point {
                x,
                y: self
                    .scale
                    .value_to_y(price_on(a, b, index).unwrap_or(a.price)),
            }
        };
        let (left, right) = (at_x(self.pane.x), at_x(self.pane.right()));
        let rightward = pb.x > pa.x;
        match (backward, rightward) {
            (true, _) => (left, right),
            (false, true) => (pa, right),
            (false, false) => (pa, left),
        }
    }
}

fn line(from: Point, to: Point) -> Shape {
    Shape::Line {
        from,
        to,
        dashed: false,
    }
}

fn label(at: Point, text: String, align: LabelAlign) -> Shape {
    Shape::Label { at, text, align }
}

/// A price as a label shows it: no decimals from a thousand up, two from one, four below.
pub fn format_price(v: f64) -> String {
    let digits = if v.abs() >= 1000.0 {
        0
    } else if v.abs() >= 1.0 {
        2
    } else {
        4
    };
    format!("{v:.digits$}")
}

/// The shapes of `drawings` placed on a frame. A drawing whose dates no longer match a bar is left out; one off
/// screen is kept, for the canvas to clip.
pub fn geometry(drawings: &[Drawing], placement: &Placement<'_>) -> Vec<DrawingGeometry> {
    drawings
        .iter()
        .filter_map(|d| {
            let at = resolve(d, placement.dates, placement.session)?;
            let handles: Vec<Point> = at.iter().map(|a| placement.point(*a)).collect();
            let shapes = shapes(d, &at, &handles, placement);
            Some(DrawingGeometry {
                id: d.id.clone(),
                color: d.color,
                shapes,
                handles,
            })
        })
        .collect()
}

fn shapes(d: &Drawing, at: &[At], handles: &[Point], place: &Placement<'_>) -> Vec<Shape> {
    let pane = place.pane;
    let mut out = Vec::new();
    match (d.kind, at, handles) {
        (DrawingKind::TrendLine, _, [pa, pb]) => out.push(line(*pa, *pb)),
        (DrawingKind::Ray, [a, b], _) => {
            let (from, to) = place.extended(*a, *b, false);
            out.push(line(from, to));
        }
        (DrawingKind::ExtendedLine, [a, b], _) => {
            let (from, to) = place.extended(*a, *b, true);
            out.push(line(from, to));
        }
        (DrawingKind::HorizontalLine, [a], [p]) => {
            out.push(line(Point::new(pane.x, p.y), Point::new(pane.right(), p.y)));
            out.push(label(
                Point::new(pane.x + 4.0, p.y),
                format_price(a.price),
                LabelAlign::Left,
            ));
        }
        (DrawingKind::HorizontalRay, [a], [p]) => {
            out.push(line(*p, Point::new(pane.right(), p.y)));
            out.push(label(*p, format_price(a.price), LabelAlign::Left));
        }
        (DrawingKind::VerticalLine, _, [p]) => {
            out.push(line(
                Point::new(p.x, pane.y),
                Point::new(p.x, pane.bottom()),
            ));
        }
        (DrawingKind::ParallelChannel, [a, b, c], [pa, pb, _]) => {
            let shift = channel_offset(*a, *b, *c);
            let moved = |p: At| At {
                index: p.index,
                price: p.price + shift,
            };
            let mid = |p: At| At {
                index: p.index,
                price: p.price + shift / 2.0,
            };
            let (qa, qb) = (place.point(moved(*a)), place.point(moved(*b)));
            out.push(Shape::Fill {
                points: vec![*pa, *pb, qb, qa],
            });
            out.push(line(*pa, *pb));
            out.push(line(qa, qb));
            out.push(Shape::Line {
                from: place.point(mid(*a)),
                to: place.point(mid(*b)),
                dashed: true,
            });
        }
        (DrawingKind::Rectangle, _, [pa, pb]) => {
            let (l, r) = (pa.x.min(pb.x), pa.x.max(pb.x));
            let (t, btm) = (pa.y.min(pb.y), pa.y.max(pb.y));
            let corners = vec![
                Point::new(l, t),
                Point::new(r, t),
                Point::new(r, btm),
                Point::new(l, btm),
            ];
            out.push(Shape::Fill {
                points: corners.clone(),
            });
            for i in 0..4 {
                out.push(line(corners[i], corners[(i + 1) % 4]));
            }
        }
        (DrawingKind::FibRetracement, [a, b], [pa, pb]) => {
            let (l, r) = (pa.x.min(pb.x), pa.x.max(pb.x));
            out.push(Shape::Line {
                from: *pa,
                to: *pb,
                dashed: true,
            });
            for (level, price) in fib_levels(*a, *b) {
                let y = place.scale.value_to_y(price);
                out.push(line(Point::new(l, y), Point::new(r, y)));
                out.push(label(
                    Point::new(l, y),
                    format!("{level} ({})", format_price(price)),
                    LabelAlign::Left,
                ));
            }
        }
        (DrawingKind::PriceRange, [a, b], [pa, pb]) => {
            let (l, r) = (pa.x.min(pb.x), pa.x.max(pb.x));
            out.push(Shape::Fill {
                points: vec![
                    Point::new(l, pa.y),
                    Point::new(r, pa.y),
                    Point::new(r, pb.y),
                    Point::new(l, pb.y),
                ],
            });
            let x = (l + r) / 2.0;
            out.push(line(Point::new(x, pa.y), Point::new(x, pb.y)));
            let change = b.price - a.price;
            let pct = if a.price != 0.0 {
                format!(" ({:+.2}%)", (b.price / a.price - 1.0) * 100.0)
            } else {
                String::new()
            };
            let bars = (b.index - a.index).round() as i64;
            let sign = if change > 0.0 { "+" } else { "" };
            out.push(label(
                Point::new(x, pb.y),
                format!("{sign}{}{pct} · {bars} bars", format_price(change)),
                LabelAlign::Center,
            ));
        }
        (DrawingKind::RiskReward, [entry, target, stop], [pe, pt, ps]) => {
            let l = pe.x.min(pt.x).min(ps.x);
            let r = pe.x.max(pt.x).max(ps.x);
            let level = |y: f32| (Point::new(l, y), Point::new(r, y));
            let (from, to) = level(pe.y);
            let ratio = reward_to_risk(entry.price, target.price, stop.price);
            for (gain, end, y) in [(true, target, pt.y), (false, stop, ps.y)] {
                let (near, far) = level(y);
                // A stop dragged past the entry leaves no gain and loss to tell apart, only the levels.
                if ratio.is_some() {
                    out.push(Shape::Zone {
                        points: vec![from, to, far, near],
                        gain,
                    });
                }
                out.push(line(near, far));
                let change = percent_from(entry.price, end.price)
                    .map_or_else(String::new, |v| format!(" ({v:+.2}%)"));
                out.push(label(
                    near,
                    format!("{}{change}", format_price(end.price)),
                    LabelAlign::Left,
                ));
            }
            out.push(Shape::Line {
                from,
                to,
                dashed: true,
            });
            let ratio = ratio.map_or_else(String::new, |v| format!(" · R/R {v:.2}"));
            out.push(label(
                from,
                format!("{}{ratio}", format_price(entry.price)),
                LabelAlign::Left,
            ));
        }
        (DrawingKind::Text, _, [p]) => {
            if let Some(text) = &d.text {
                out.push(label(*p, text.clone(), LabelAlign::Left));
            }
            return out;
        }
        _ => {}
    }
    // Any other drawing's label sits by its first point.
    if let (Some(text), Some(p)) = (&d.text, handles.first()) {
        out.push(label(*p, text.clone(), LabelAlign::Left));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bars() -> Vec<Bar> {
        (1..=10)
            .map(|d| Bar {
                date: format!("2026-12-{d:02}"),
                open: Some(100.0 + d as f64),
                high: Some(102.0 + d as f64),
                low: Some(99.0 + d as f64),
                close: 101.0 + d as f64,
                volume: Some(1.0),
            })
            .collect()
    }

    fn p(date: &str, price: f64) -> PointInput {
        PointInput {
            date: Some(date.to_owned()),
            price: Some(price),
        }
    }

    fn add(
        drawings: &[Drawing],
        kind: DrawingKind,
        points: Vec<PointInput>,
    ) -> Result<DrawingApplied, DrawingError> {
        apply(
            drawings,
            DrawingCommand::Add {
                kind,
                points,
                text: None,
                color: None,
            },
            &bars(),
            Session::TradingDay,
            Source::Agent,
        )
    }

    #[test]
    fn schema_names_every_kind() {
        let schema = command_schema();
        for k in DrawingKind::ALL {
            assert!(schema.contains(&format!("\"{}\"", k.name())));
        }
        assert!(schema.contains("\"maxLength\": 200"));
    }

    #[test]
    fn add_checks_points_and_hands_out_ids() {
        let first = add(
            &[],
            DrawingKind::TrendLine,
            vec![p("2026-12-01", 100.0), p("2026-12-05", 110.0)],
        )
        .unwrap();
        assert_eq!(first.id.as_deref(), Some("d1"));
        assert_eq!(first.drawings[0].source, Source::Agent);
        let second = add(
            &first.drawings,
            DrawingKind::HorizontalLine,
            vec![PointInput {
                date: None,
                price: Some(105.0),
            }],
        )
        .unwrap();
        assert_eq!(second.id.as_deref(), Some("d2"));
        assert_eq!(second.drawings[1].points[0].date, "2026-12-10");

        let vertical = add(
            &[],
            DrawingKind::VerticalLine,
            vec![PointInput {
                date: Some("2026-12-03".into()),
                price: None,
            }],
        )
        .unwrap();
        assert_eq!(vertical.drawings[0].points[0].price, 104.0);

        let err = add(&[], DrawingKind::TrendLine, vec![p("2026-12-01", 1.0)]).unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::BadPoints);
        let err = add(
            &[],
            DrawingKind::TrendLine,
            vec![p("2026-12-01", 1.0), p("2026-11-30", 2.0)],
        )
        .unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::NoBar);
        assert!(err.message.contains("2026-12-01 to 2026-12-10"));
        let err = add(
            &[],
            DrawingKind::Ray,
            vec![
                PointInput {
                    date: Some("2026-12-01".into()),
                    price: None,
                },
                p("2026-12-02", 1.0),
            ],
        )
        .unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::BadPoints);
        let err = add(&[], DrawingKind::Text, vec![p("2026-12-01", 1.0)]).unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::BadText);
        let err = apply(
            &[],
            DrawingCommand::Add {
                kind: DrawingKind::Rectangle,
                points: vec![p("2026-12-01", 1.0), p("2026-12-02", 2.0)],
                text: None,
                color: Some(COLOR_SLOTS),
            },
            &bars(),
            Session::TradingDay,
            Source::User,
        )
        .unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::BadColor);
        let err = apply(
            &[],
            DrawingCommand::List,
            &[],
            Session::TradingDay,
            Source::User,
        );
        assert!(err.is_ok());
        let err = add_on_empty();
        assert_eq!(err.code, DrawingErrorCode::NoBars);
    }

    fn add_on_empty() -> DrawingError {
        apply(
            &[],
            DrawingCommand::Add {
                kind: DrawingKind::HorizontalLine,
                points: vec![PointInput {
                    date: None,
                    price: Some(1.0),
                }],
                text: None,
                color: None,
            },
            &[],
            Session::TradingDay,
            Source::User,
        )
        .unwrap_err()
    }

    #[test]
    fn locks_guard_changes_and_clear_keeps_them() {
        let one = add(
            &[],
            DrawingKind::HorizontalLine,
            vec![PointInput {
                date: None,
                price: Some(105.0),
            }],
        )
        .unwrap()
        .drawings;
        let run = |drawings: &[Drawing], command| {
            apply(
                drawings,
                command,
                &bars(),
                Session::TradingDay,
                Source::User,
            )
        };
        let locked = run(
            &one,
            DrawingCommand::Update {
                id: "d1".into(),
                points: None,
                text: None,
                color: None,
                locked: Some(true),
            },
        )
        .unwrap()
        .drawings;
        let err = run(&locked, DrawingCommand::Remove { id: "d1".into() }).unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::Locked);
        let err = run(
            &locked,
            DrawingCommand::Update {
                id: "d1".into(),
                points: None,
                text: None,
                color: Some(2),
                locked: None,
            },
        )
        .unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::Locked);
        assert_eq!(
            run(&locked, DrawingCommand::Clear { source: None })
                .unwrap()
                .drawings,
            locked
        );
        let err = run(&locked, DrawingCommand::Remove { id: "d9".into() }).unwrap_err();
        assert_eq!(err.code, DrawingErrorCode::NotFound);
        assert!(err.message.contains("d1"));
        // Clear by source keeps the other source's drawings.
        assert_eq!(
            run(
                &one,
                DrawingCommand::Clear {
                    source: Some(Source::User)
                }
            )
            .unwrap()
            .drawings,
            one
        );
        assert!(
            run(
                &one,
                DrawingCommand::Clear {
                    source: Some(Source::Agent)
                }
            )
            .unwrap()
            .drawings
            .is_empty()
        );
    }

    #[test]
    fn readings_follow_the_lines_to_the_last_bar() {
        let read = |kind, points| {
            let d = add(&[], kind, points).unwrap().drawings.remove(0);
            readings(&d, &bars(), Session::TradingDay).values
        };
        // 100 on the 1st, 104 on the 5th: one a bar, so 109 on the 10th.
        let ray = read(
            DrawingKind::Ray,
            vec![p("2026-12-01", 100.0), p("2026-12-05", 104.0)],
        );
        assert_eq!(ray[0].label, "atLast");
        assert!((ray[0].value - 109.0).abs() < 1e-9);
        let segment = read(
            DrawingKind::TrendLine,
            vec![p("2026-12-01", 100.0), p("2026-12-05", 104.0)],
        );
        assert!(segment.is_empty());
        let fib = read(
            DrawingKind::FibRetracement,
            vec![p("2026-12-01", 100.0), p("2026-12-05", 200.0)],
        );
        assert_eq!(fib.len(), FIB_LEVELS.len());
        let half = fib.iter().find(|r| r.label == "0.5").unwrap();
        assert!((half.value - 150.0).abs() < 1e-9);
        let range = read(
            DrawingKind::PriceRange,
            vec![p("2026-12-01", 100.0), p("2026-12-05", 110.0)],
        );
        assert_eq!(range[1].label, "changePercent");
        assert!((range[1].value - 10.0).abs() < 1e-9);
        assert_eq!(range[2].value, 4.0);
        let channel = read(
            DrawingKind::ParallelChannel,
            vec![
                p("2026-12-01", 100.0),
                p("2026-12-05", 104.0),
                p("2026-12-03", 110.0),
            ],
        );
        assert!((channel[0].value - 117.0).abs() < 1e-9);
        assert!((channel[1].value - 109.0).abs() < 1e-9);
    }

    #[test]
    fn a_risk_reward_reads_its_ratio_either_way_and_refuses_a_stop_on_the_target_side() {
        let plan = |entry, target, stop| {
            add(
                &[],
                DrawingKind::RiskReward,
                vec![
                    p("2026-12-02", entry),
                    p("2026-12-06", target),
                    p("2026-12-06", stop),
                ],
            )
        };
        // Long 100 to 120 with a stop at 90 seeks 20 for 10; short 100 to 85 with a stop at 105 seeks 15 for 5.
        for (points, target, stop, ratio) in [
            ((100.0, 120.0, 90.0), 20.0, -10.0, 2.0),
            ((100.0, 85.0, 105.0), -15.0, 5.0, 3.0),
        ] {
            let d = plan(points.0, points.1, points.2)
                .unwrap()
                .drawings
                .remove(0);
            let read = readings(&d, &bars(), Session::TradingDay).values;
            let value = |label: &str| read.iter().find(|r| r.label == label).unwrap().value;
            assert!((value("targetPercent") - target).abs() < 1e-9);
            assert!((value("stopPercent") - stop).abs() < 1e-9);
            assert!((value("rewardToRisk") - ratio).abs() < 1e-9);
        }
        for (entry, target, stop) in [(100.0, 120.0, 110.0), (100.0, 100.0, 90.0)] {
            assert_eq!(
                plan(entry, target, stop).unwrap_err().code,
                DrawingErrorCode::BadPoints
            );
        }
    }

    #[test]
    fn geometry_places_points_on_their_bars_and_extends_lines() {
        let drawings = add(
            &[],
            DrawingKind::ExtendedLine,
            vec![p("2026-12-04", 100.0), p("2026-12-06", 102.0)],
        )
        .unwrap()
        .drawings;
        let all = bars();
        let dates: Vec<&str> = all.iter().map(|b| b.date.as_str()).collect();
        let viewport = Viewport::new(10.0, 9.5);
        let scale = Scale::new(90.0, 110.0, 0.0, 200.0);
        let pane = Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 200.0,
        };
        let place = Placement {
            dates: &dates,
            session: Session::TradingDay,
            viewport: &viewport,
            pane,
            scale: &scale,
        };
        let g = geometry(&drawings, &place);
        assert_eq!(g.len(), 1);
        // Bar 3 sits at 100 - (9.5 - 3) * 10 = 35; bar 5 at 55.
        assert_eq!(g[0].handles[0].x, viewport.index_to_x(3, 100.0));
        assert_eq!(g[0].handles[1].x, viewport.index_to_x(5, 100.0));
        let Shape::Line { from, to, .. } = &g[0].shapes[0] else {
            panic!("a line");
        };
        assert_eq!((from.x, to.x), (0.0, 100.0));
        assert!((from.y - scale.value_to_y(100.0 - 3.5)).abs() < 1e-3);
        assert!((to.y - scale.value_to_y(100.0 + 6.5)).abs() < 1e-3);

        // A date gone from the data leaves the drawing out.
        let gone = Placement {
            dates: &dates[5..],
            ..place
        };
        assert!(geometry(&drawings, &gone).is_empty());
    }
}
