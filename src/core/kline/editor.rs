//! Drawing with the pointer: placing a new drawing's points, selecting a drawing, and dragging it or one of its
//! handles. The editor only decides; the view feeds it presses, moves and releases in the chart's points and shows
//! what it hands back.

use super::Point;
use super::drawing::{
    Anchor, Drawing, DrawingGeometry, DrawingKind, Placement, Shape, Source, next_id,
};

/// How far from a line or handle a mouse press still takes it, in points.
pub const MOUSE_REACH: f32 = 6.0;
/// How far from a line or handle a finger still takes it, in points.
pub const TOUCH_REACH: f32 = 14.0;
/// How far a press must move to count as a drag, in points.
const DRAG: f32 = 5.0;
/// The words of a note placed with the pointer, until the app changes them.
pub const NOTE: &str = "Note";

/// What a press landed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// One of the drawing's points.
    Handle(usize),
    /// The drawing itself: it moves whole.
    Body,
}

/// A drawing under the pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// Which drawing.
    pub id: String,
    /// Which part of it.
    pub target: Target,
}

/// The topmost drawing within `reach` of `at`: a handle before a line before a fill, later drawings over earlier
/// ones. A note is taken at its handle.
#[must_use]
pub fn hit(geometry: &[DrawingGeometry], at: Point, reach: f32) -> Option<Hit> {
    let near = |p: Point| distance(p, at) <= reach;
    for g in geometry.iter().rev() {
        if let Some(i) = g.handles.iter().position(|h| near(*h)) {
            return Some(Hit {
                id: g.id.clone(),
                target: Target::Handle(i),
            });
        }
    }
    for g in geometry.iter().rev() {
        let on_line = g.shapes.iter().any(|s| match s {
            Shape::Line { from, to, .. } => segment_distance(at, *from, *to) <= reach,
            _ => false,
        });
        if on_line {
            return Some(Hit {
                id: g.id.clone(),
                target: Target::Body,
            });
        }
    }
    for g in geometry.iter().rev() {
        let inside = g.shapes.iter().any(|s| match s {
            Shape::Fill { points } | Shape::Zone { points, .. } => contains(points, at),
            _ => false,
        });
        if inside {
            return Some(Hit {
                id: g.id.clone(),
                target: Target::Body,
            });
        }
    }
    None
}

fn distance(a: Point, b: Point) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn segment_distance(p: Point, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    if length <= f32::EPSILON {
        return distance(p, a);
    }
    let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0.0, 1.0);
    distance(p, Point::new(a.x + t * dx, a.y + t * dy))
}

fn contains(polygon: &[Point], p: Point) -> bool {
    let mut inside = false;
    let mut j = polygon.len().wrapping_sub(1);
    for (i, a) in polygon.iter().enumerate() {
        let b = polygon[j];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// What an input did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcome {
    /// The input was the editor's: the chart neither pans nor zooms with it.
    pub consumed: bool,
    /// The drawings to show now, while a drag is under way or once a change is made.
    pub drawings: Option<Vec<Drawing>>,
    /// The change is done: the app hears the new list.
    pub committed: bool,
    /// A drawing tool finished a drawing: its id.
    pub created: Option<String>,
    /// The selection changed to this.
    pub selection: Option<Option<String>>,
}

#[derive(Debug, Clone, Default)]
enum State {
    #[default]
    Idle,
    /// A drawing tool has some of its points.
    Placing {
        kind: DrawingKind,
        points: Vec<Anchor>,
        /// Where the pointer went down, while it is down.
        press: Option<Point>,
        /// Where the pointer is, for the preview.
        hover: Option<Anchor>,
    },
    /// The pointer went down on a drawing.
    Pressed {
        target: Target,
        from: Point,
        original: Drawing,
        moved: bool,
    },
}

/// The pointer's work on the drawings.
#[derive(Debug, Clone, Default)]
pub struct Editor {
    selected: Option<String>,
    state: State,
}

impl Editor {
    /// The selected drawing's id.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Whether a drawing tool has some of its points down.
    #[must_use]
    pub fn placing(&self) -> bool {
        matches!(self.state, State::Placing { .. })
    }

    /// Whether the pointer is down on a drawing.
    #[must_use]
    pub fn pressed(&self) -> bool {
        matches!(self.state, State::Pressed { .. })
    }

    /// The drawing being placed, with the pointer standing in for its points still to come.
    #[must_use]
    pub fn preview(&self) -> Option<Drawing> {
        let State::Placing {
            kind,
            points,
            hover,
            ..
        } = &self.state
        else {
            return None;
        };
        let mut points = points.clone();
        if let Some(hover) = hover {
            while points.len() < kind.points() {
                points.push(hover.clone());
            }
        }
        (points.len() == kind.points()).then(|| Drawing {
            id: String::new(),
            kind: *kind,
            points,
            text: (*kind == DrawingKind::Text).then(|| NOTE.to_owned()),
            ..Drawing::default()
        })
    }

    /// Whether a press at `at` would be the editor's: a drawing tool is on, or it lands on a drawing.
    #[must_use]
    pub fn claims(
        &self,
        tool: Option<DrawingKind>,
        geometry: &[DrawingGeometry],
        at: Point,
        reach: f32,
    ) -> bool {
        tool.is_some() || hit(geometry, at, reach).is_some()
    }

    /// The pointer went down at `at`.
    pub fn press(
        &mut self,
        tool: Option<DrawingKind>,
        drawings: &[Drawing],
        place: &Placement<'_>,
        geometry: &[DrawingGeometry],
        at: Point,
        reach: f32,
    ) -> Outcome {
        if let Some(kind) = tool {
            let Some(anchor) = place.anchor_at(at) else {
                return consumed();
            };
            let mut points = match std::mem::take(&mut self.state) {
                State::Placing {
                    kind: placing,
                    points,
                    ..
                } if placing == kind => points,
                _ => Vec::new(),
            };
            points.push(anchor.clone());
            if points.len() >= kind.points() {
                return self.finish(kind, points, drawings);
            }
            self.state = State::Placing {
                kind,
                points,
                press: Some(at),
                hover: Some(anchor),
            };
            return consumed();
        }
        self.state = State::Idle;
        let Some(hit) = hit(geometry, at, reach) else {
            return Outcome {
                selection: self.select(None),
                ..Outcome::default()
            };
        };
        let Some(original) = drawings.iter().find(|d| d.id == hit.id).cloned() else {
            return Outcome::default();
        };
        let selection = self.select(Some(hit.id));
        self.state = State::Pressed {
            target: hit.target,
            from: at,
            original,
            moved: false,
        };
        Outcome {
            consumed: true,
            selection,
            ..Outcome::default()
        }
    }

    /// The pointer moved to `at`, pressed or not.
    pub fn moved(&mut self, drawings: &[Drawing], place: &Placement<'_>, at: Point) -> Outcome {
        match &mut self.state {
            State::Idle => Outcome::default(),
            State::Placing { press, hover, .. } => {
                *hover = place.anchor_at(at).or(hover.take());
                Outcome {
                    consumed: press.is_some(),
                    ..Outcome::default()
                }
            }
            State::Pressed {
                target,
                from,
                original,
                moved,
            } => {
                *moved |= distance(*from, at) > DRAG;
                if !*moved || original.locked {
                    return consumed();
                }
                let changed = dragged(original, *target, *from, at, place);
                Outcome {
                    consumed: true,
                    drawings: Some(replaced(drawings, changed)),
                    ..Outcome::default()
                }
            }
        }
    }

    /// The pointer went up at `at`.
    pub fn release(&mut self, drawings: &[Drawing], place: &Placement<'_>, at: Point) -> Outcome {
        match std::mem::take(&mut self.state) {
            State::Idle => Outcome::default(),
            State::Placing {
                kind,
                mut points,
                press,
                hover,
            } => {
                // A drag from the first point places the next one where it ends.
                if press.is_some_and(|p| distance(p, at) > DRAG)
                    && let Some(anchor) = place.anchor_at(at)
                {
                    points.push(anchor);
                    if points.len() >= kind.points() {
                        return self.finish(kind, points, drawings);
                    }
                }
                let consumed = press.is_some();
                self.state = State::Placing {
                    kind,
                    points,
                    press: None,
                    hover,
                };
                Outcome {
                    consumed,
                    ..Outcome::default()
                }
            }
            State::Pressed {
                target,
                from,
                original,
                moved,
            } => {
                if !moved || original.locked {
                    return consumed();
                }
                let changed = dragged(&original, target, from, at, place);
                Outcome {
                    consumed: true,
                    drawings: Some(replaced(drawings, changed)),
                    committed: true,
                    ..Outcome::default()
                }
            }
        }
    }

    /// Escape: drops the points placed so far, puts a dragged drawing back, or clears the selection.
    pub fn cancel(&mut self, drawings: &[Drawing]) -> Outcome {
        match std::mem::take(&mut self.state) {
            State::Placing { .. } => consumed(),
            State::Pressed { original, .. } => Outcome {
                consumed: true,
                drawings: Some(replaced(drawings, original)),
                ..Outcome::default()
            },
            State::Idle => Outcome {
                consumed: self.selected.is_some(),
                selection: self.select(None),
                ..Outcome::default()
            },
        }
    }

    /// Delete: removes the selected drawing unless it is locked.
    pub fn delete(&mut self, drawings: &[Drawing]) -> Outcome {
        let Some(id) = self.selected.clone() else {
            return Outcome::default();
        };
        if drawings.iter().any(|d| d.id == id && d.locked) {
            return consumed();
        }
        self.state = State::Idle;
        Outcome {
            consumed: true,
            drawings: Some(drawings.iter().filter(|d| d.id != id).cloned().collect()),
            committed: true,
            selection: self.select(None),
            ..Outcome::default()
        }
    }

    /// Drops a selection whose drawing is gone, after the app changed the list.
    pub fn forget_missing(&mut self, drawings: &[Drawing]) -> Option<Option<String>> {
        let id = self.selected.as_ref()?;
        if drawings.iter().any(|d| &d.id == id) {
            return None;
        }
        self.select(None)
    }

    /// The tool changed or went off: the points placed so far are dropped.
    pub fn tool_changed(&mut self) {
        if self.placing() {
            self.state = State::Idle;
        }
    }

    fn select(&mut self, id: Option<String>) -> Option<Option<String>> {
        (self.selected != id).then(|| {
            self.selected.clone_from(&id);
            id
        })
    }

    fn finish(&mut self, kind: DrawingKind, points: Vec<Anchor>, drawings: &[Drawing]) -> Outcome {
        let id = next_id(drawings);
        let drawing = Drawing {
            id: id.clone(),
            kind,
            points,
            text: (kind == DrawingKind::Text).then(|| NOTE.to_owned()),
            color: 0,
            locked: false,
            source: Source::User,
        };
        let mut next = drawings.to_vec();
        next.push(drawing);
        self.state = State::Idle;
        Outcome {
            consumed: true,
            drawings: Some(next),
            committed: true,
            selection: self.select(Some(id.clone())),
            created: Some(id),
        }
    }
}

fn consumed() -> Outcome {
    Outcome {
        consumed: true,
        ..Outcome::default()
    }
}

fn replaced(drawings: &[Drawing], changed: Drawing) -> Vec<Drawing> {
    drawings
        .iter()
        .map(|d| {
            if d.id == changed.id {
                changed.clone()
            } else {
                d.clone()
            }
        })
        .collect()
}

/// `original` after the pointer moved from `from` to `to` on `target`: a handle goes where the pointer is; the whole
/// drawing moves by whole bars and by the same height on screen, so it keeps its shape on a log scale too.
fn dragged(
    original: &Drawing,
    target: Target,
    from: Point,
    to: Point,
    place: &Placement<'_>,
) -> Drawing {
    let mut next = original.clone();
    match target {
        Target::Handle(i) => {
            if let (Some(point), Some(anchor)) = (next.points.get_mut(i), place.anchor_at(to)) {
                *point = anchor;
            }
        }
        Target::Body => {
            let indices: Option<Vec<usize>> = next
                .points
                .iter()
                .map(|a| place.index_of(&a.date))
                .collect();
            let Some(indices) = indices else {
                return next;
            };
            let last = place.dates.len().saturating_sub(1) as i64;
            let wanted = (place.bar_offset(from, to)).round() as i64;
            let low = indices.iter().min().copied().unwrap_or(0) as i64;
            let high = indices.iter().max().copied().unwrap_or(0) as i64;
            let shift = wanted.clamp(-low, last - high);
            let dy = to.y - from.y;
            for (point, index) in next.points.iter_mut().zip(indices) {
                let moved = (index as i64 + shift) as usize;
                point.date = place.dates[moved].to_owned();
                point.price = place.price_shifted(point.price, dy);
            }
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::kline::{Rect, Scale, Session, Viewport};

    struct Chart {
        dates: Vec<String>,
        viewport: Viewport,
        scale: Scale,
        pane: Rect,
    }

    impl Chart {
        fn new() -> Self {
            Self {
                dates: (1..=20).map(|d| format!("2026-11-{d:02}")).collect(),
                // 10 pt a bar, the last bar's center 5 pt from the right edge.
                viewport: Viewport::new(10.0, 19.5),
                // 100 at the top, 0 at the bottom of a 200 pt pane.
                scale: Scale::new(0.0, 100.0, 0.0, 200.0),
                pane: Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 200.0,
                    height: 200.0,
                },
            }
        }

        fn with<R>(&self, f: impl FnOnce(&Placement<'_>) -> R) -> R {
            let dates: Vec<&str> = self.dates.iter().map(String::as_str).collect();
            f(&Placement {
                dates: &dates,
                session: Session::TradingDay,
                viewport: &self.viewport,
                pane: self.pane,
                scale: &self.scale,
            })
        }

        fn geometry(&self, drawings: &[Drawing]) -> Vec<DrawingGeometry> {
            self.with(|p| super::super::drawing::geometry(drawings, p))
        }
    }

    fn at(x: f32, y: f32) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn two_taps_or_a_drag_place_a_trend_line() {
        let chart = Chart::new();
        let mut editor = Editor::default();
        let tool = Some(DrawingKind::TrendLine);
        let out = chart.with(|p| editor.press(tool, &[], p, &[], at(25.0, 100.0), MOUSE_REACH));
        assert!(out.consumed && out.drawings.is_none());
        chart.with(|p| editor.release(&[], p, at(25.0, 100.0)));
        assert!(editor.placing());
        chart.with(|p| editor.moved(&[], p, at(105.0, 40.0)));
        let preview = editor.preview().expect("a preview");
        assert_eq!(preview.points[1].date, "2026-11-11");
        let out = chart.with(|p| editor.press(tool, &[], p, &[], at(105.0, 40.0), MOUSE_REACH));
        let drawings = out.drawings.expect("the new list");
        assert!(out.committed);
        assert_eq!(out.created.as_deref(), Some("d1"));
        assert_eq!(out.selection, Some(Some("d1".to_owned())));
        let d = &drawings[0];
        assert_eq!(d.source, Source::User);
        assert_eq!(d.points[0].date, "2026-11-03");
        assert!((d.points[0].price - 50.0).abs() < 1e-9);
        assert!((d.points[1].price - 80.0).abs() < 1e-9);

        // The same line in one drag.
        let mut editor = Editor::default();
        chart.with(|p| editor.press(tool, &[], p, &[], at(25.0, 100.0), MOUSE_REACH));
        chart.with(|p| editor.moved(&[], p, at(60.0, 80.0)));
        let out = chart.with(|p| editor.release(&[], p, at(105.0, 40.0)));
        assert_eq!(
            out.drawings.expect("placed")[0].points[1].date,
            "2026-11-11"
        );
    }

    #[test]
    fn a_press_on_a_drawing_selects_it_and_a_drag_moves_it() {
        let chart = Chart::new();
        let line = Drawing {
            id: "d1".into(),
            kind: DrawingKind::TrendLine,
            points: vec![
                Anchor {
                    date: "2026-11-03".into(),
                    price: 50.0,
                },
                Anchor {
                    date: "2026-11-11".into(),
                    price: 80.0,
                },
            ],
            ..Drawing::default()
        };
        let drawings = vec![line];
        let geometry = chart.geometry(&drawings);
        let mut editor = Editor::default();

        // Off the line: nothing is taken, and the chart pans.
        let out = chart
            .with(|p| editor.press(None, &drawings, p, &geometry, at(150.0, 190.0), MOUSE_REACH));
        assert!(!out.consumed);
        chart.with(|p| editor.release(&drawings, p, at(150.0, 190.0)));

        // The middle of the line: the body moves two bars right and 20 pt up, which is 10 in price.
        let out = chart
            .with(|p| editor.press(None, &drawings, p, &geometry, at(65.0, 70.0), MOUSE_REACH));
        assert!(out.consumed);
        assert_eq!(out.selection, Some(Some("d1".to_owned())));
        chart.with(|p| editor.moved(&drawings, p, at(85.0, 50.0)));
        let out = chart.with(|p| editor.release(&drawings, p, at(85.0, 50.0)));
        assert!(out.committed);
        let moved = &out.drawings.expect("moved")[0];
        assert_eq!(moved.points[0].date, "2026-11-05");
        assert_eq!(moved.points[1].date, "2026-11-13");
        assert!((moved.points[0].price - 60.0).abs() < 1e-9);

        // A handle: only that point moves.
        let out = chart
            .with(|p| editor.press(None, &drawings, p, &geometry, at(105.0, 40.0), MOUSE_REACH));
        assert!(out.consumed);
        chart.with(|p| editor.moved(&drawings, p, at(145.0, 20.0)));
        let out = chart.with(|p| editor.release(&drawings, p, at(145.0, 20.0)));
        let moved = &out.drawings.expect("moved")[0];
        assert_eq!(moved.points[0], drawings[0].points[0]);
        assert_eq!(moved.points[1].date, "2026-11-15");
        assert!((moved.points[1].price - 90.0).abs() < 1e-9);

        // Delete removes the selection; a press on empty space clears it.
        let out = editor.delete(&drawings);
        assert!(out.committed && out.drawings.expect("deleted").is_empty());
        assert_eq!(editor.selected(), None);
    }

    #[test]
    fn a_locked_drawing_selects_but_stays_put() {
        let chart = Chart::new();
        let level = Drawing {
            id: "d1".into(),
            kind: DrawingKind::HorizontalLine,
            points: vec![Anchor {
                date: "2026-11-20".into(),
                price: 50.0,
            }],
            locked: true,
            ..Drawing::default()
        };
        let drawings = vec![level];
        let geometry = chart.geometry(&drawings);
        let mut editor = Editor::default();
        let out = chart
            .with(|p| editor.press(None, &drawings, p, &geometry, at(40.0, 102.0), MOUSE_REACH));
        assert!(out.consumed);
        let out = chart.with(|p| editor.moved(&drawings, p, at(40.0, 60.0)));
        assert!(out.drawings.is_none());
        let out = chart.with(|p| editor.release(&drawings, p, at(40.0, 60.0)));
        assert!(!out.committed);
        let out = editor.delete(&drawings);
        assert!(out.drawings.is_none());
        assert_eq!(editor.selected(), Some("d1"));
    }

    #[test]
    fn hits_prefer_handles_then_lines_then_fills() {
        let chart = Chart::new();
        let anchor = |d: &str, price| Anchor {
            date: d.into(),
            price,
        };
        let drawings = vec![
            Drawing {
                id: "box".into(),
                kind: DrawingKind::Rectangle,
                points: vec![anchor("2026-11-01", 20.0), anchor("2026-11-20", 80.0)],
                ..Drawing::default()
            },
            Drawing {
                id: "line".into(),
                kind: DrawingKind::HorizontalLine,
                points: vec![anchor("2026-11-10", 50.0)],
                ..Drawing::default()
            },
        ];
        let geometry = chart.geometry(&drawings);
        assert_eq!(
            hit(&geometry, at(30.0, 101.0), MOUSE_REACH).map(|h| h.id),
            Some("line".to_owned())
        );
        assert_eq!(
            hit(&geometry, at(30.0, 80.0), MOUSE_REACH),
            Some(Hit {
                id: "box".into(),
                target: Target::Body
            })
        );
        assert_eq!(
            hit(&geometry, at(5.0, 160.0), MOUSE_REACH),
            Some(Hit {
                id: "box".into(),
                target: Target::Handle(0)
            })
        );
        assert_eq!(hit(&geometry, at(30.0, 190.0), MOUSE_REACH), None);
    }
}
