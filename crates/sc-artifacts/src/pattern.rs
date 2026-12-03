//! A drawn pattern: what an exporter needs, in whole micrometres, with nothing about how it was drafted.
use sc_core::ontology::NotchProfileBindings;
use sc_geometry::Point;
use sc_store::Value;
use sc_units::pure;
use std::collections::BTreeMap;

/// A straight internal line: a dart leg, a fold or a grainline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Line {
    /// Where it starts.
    pub from: Point,
    /// Where it ends.
    pub to: Point,
}

/// What a mark on a piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MarkKind {
    /// A V notch in the cut edge.
    VNotch,
    /// A slit notch in the cut edge.
    SlitNotch,
    /// A drilled hole.
    Drill,
    /// A cut-edge mark whose physical shape is owned by a selected profile.
    ProfileNotch(NotchProfileBindings),
}

impl MarkKind {
    /// Whether this mark belongs to the cut edge.
    #[must_use]
    pub fn is_cut_notch(self) -> bool {
        self != Self::Drill
    }
}

/// A mark at a point, with the direction it faces when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mark {
    /// What it is.
    pub kind: MarkKind,
    /// Where it is.
    pub at: Point,
    /// A point it aims at, inward from the edge for a notch. For a profile notch it supplies direction.
    pub toward: Point,
}

/// One line of label text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Text {
    /// Where it starts.
    pub at: Point,
    /// What it says.
    pub text: String,
}

/// What kind of closure takes up cloth on a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClosureKind {
    /// Two legs meeting at an apex, stitched together.
    Dart,
    /// A fold stitched down part of its length.
    Tuck,
    /// A fold pressed and held at the seam.
    Pleat,
    /// A range drawn up to a shorter length.
    Gather,
}

/// A closure with its meaning, not its line art: where it takes cloth from and how much.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Closure {
    /// What kind it is.
    pub kind: ClosureKind,
    /// Its name on this piece, which a seam or a report refers to.
    pub name: String,
    /// Where the range it takes up starts on the sew line. For a dart, its near leg's top.
    pub from: Point,
    /// Where that range ends. For a dart, its far leg's top.
    pub to: Point,
    /// A dart's apex.
    pub apex: Option<Point>,
    /// How much it removes from the sewn length of the edge it sits on, in micrometres.
    pub intake: i64,
}

/// One drawn piece.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawnPiece {
    /// The piece's name, as in `front`.
    pub name: String,
    /// The size it was drawn at, as in `M`.
    pub size: String,
    /// How many to cut.
    pub quantity: u32,
    /// The cut boundary, allowances included, as a closed polyline.
    pub cut: Vec<Point>,
    /// The sew line, as a closed polyline.
    pub sew: Vec<Point>,
    /// The grainline, directed.
    pub grain: Line,
    /// Internal lines.
    pub internal: Vec<Line>,
    /// Notches and drill holes.
    pub marks: Vec<Mark>,
    /// Label lines.
    pub labels: Vec<Text>,
    /// Darts, tucks, pleats and gathers, which a seam's length accounts for.
    pub closures: Vec<Closure>,
    /// The points a grading engine moves, each by name.
    pub grade_points: Vec<GradePoint>,
}

impl DrawnPiece {
    /// Full span of the cut boundary perpendicular to the grainline, rounded to whole micrometres.
    ///
    /// Returns `None` if fewer than three cut vertices are available or the grainline has no direction.
    #[must_use]
    pub fn across_grain_width(&self) -> Option<i64> {
        self.across_grain_width_of(&self.cut)
    }

    /// Full span of the sew boundary across the grain when that contour is sent for downstream allowance.
    /// Returns `None` if the sew boundary or grain direction is unavailable.
    #[must_use]
    pub fn across_grain_sew_width(&self) -> Option<i64> {
        self.across_grain_width_of(&self.sew)
    }

    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    fn across_grain_width_of(&self, boundary: &[Point]) -> Option<i64> {
        let dx = self.grain.to.x() - self.grain.from.x();
        let dy = self.grain.to.y() - self.grain.from.y();
        if boundary.len() < 3 || (dx == 0 && dy == 0) {
            return None;
        }

        let mut projections = boundary.iter().map(|point| {
            let x = point.x() - self.grain.from.x();
            let y = point.y() - self.grain.from.y();
            i128::from(dx) * i128::from(y) - i128::from(dy) * i128::from(x)
        });
        let first = projections.next()?;
        let (low, high) = projections.fold((first, first), |(low, high), projection| {
            (low.min(projection), high.max(projection))
        });
        let width = (high - low) as f64 / pure::hypot(dx as f64, dy as f64);
        Some(width.round() as i64)
    }

    /// Smallest sampled bend radius of the cut boundary, in micrometres.
    ///
    /// This estimates bends from three consecutive polyline points. Turns of half a radian
    /// or more are treated as corners. Returns `None` if there is no measurable sampled bend.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn sampled_cut_radius(&self) -> Option<f64> {
        const CORNER_TURN: f64 = 0.5;
        const STRAIGHT_TURN: f64 = 1e-6;
        let vector =
            |from: &Point, to: &Point| ((to.x() - from.x()) as f64, (to.y() - from.y()) as f64);
        let cut = &self.cut;
        let mut least: Option<f64> = None;
        for index in 0..cut.len() {
            let (a, b, c) = (
                cut.get(index)?,
                cut.get((index + 1) % cut.len())?,
                cut.get((index + 2) % cut.len())?,
            );
            let (ux, uy) = vector(a, b);
            let (vx, vy) = vector(b, c);
            let (lu, lv) = (pure::hypot(ux, uy), pure::hypot(vx, vy));
            if lu == 0.0 || lv == 0.0 {
                continue;
            }
            let cross = (ux * vy - uy * vx).abs();
            let turn = pure::atan2(cross, ux * vx + uy * vy);
            if turn <= STRAIGHT_TURN || turn >= CORNER_TURN {
                continue;
            }
            let (wx, wy) = vector(a, c);
            let radius = lu * lv * pure::hypot(wx, wy) / (2.0 * cross);
            least = Some(least.map_or(radius, |current| current.min(radius)));
        }
        least
    }
}

/// A named point on a piece's sew line, which a grade rule moves.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GradePoint {
    /// Its name on this piece.
    pub name: String,
    /// Where it is.
    pub at: Point,
}

/// A pocket: where it opens on the piece it serves, which way, how, and what it is made of.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pocket {
    /// Its name.
    pub name: String,
    /// The piece it serves.
    pub piece: String,
    /// Where its opening starts, which with `to` gives its orientation.
    pub from: Point,
    /// Where its opening stops.
    pub to: Point,
    /// How it opens.
    pub opening: String,
    /// The pieces it is made of.
    pub pieces: Vec<String>,
}

impl Pocket {
    /// The pocket as a value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let point = |at: Point| Value::List(vec![Value::Int(at.x()), Value::Int(at.y())]);
        let mut fields = BTreeMap::new();
        fields.insert("name".to_owned(), Value::Text(self.name.clone()));
        fields.insert("piece".to_owned(), Value::Text(self.piece.clone()));
        fields.insert("from".to_owned(), point(self.from));
        fields.insert("to".to_owned(), point(self.to));
        fields.insert("opening".to_owned(), Value::Text(self.opening.clone()));
        fields.insert(
            "pieces".to_owned(),
            Value::List(self.pieces.iter().cloned().map(Value::Text).collect()),
        );
        Value::Object(fields)
    }
}

/// A button and its hole. The hole's length is worked out from the button, and no other length of it exists.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ButtonPair {
    /// Its name.
    pub name: String,
    /// The button's size, in micrometres.
    pub size: i64,
    /// What the hole came to, in micrometres.
    pub hole_length: i64,
    /// The piece the button is on.
    pub button_piece: String,
    /// Where the button goes.
    pub button_at: Point,
    /// The piece the hole is in.
    pub hole_piece: String,
    /// Where the hole starts.
    pub hole_from: Point,
    /// Where the hole stops.
    pub hole_to: Point,
}

impl ButtonPair {
    /// The pair as a value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let point = |at: Point| Value::List(vec![Value::Int(at.x()), Value::Int(at.y())]);
        let mut fields = BTreeMap::new();
        fields.insert("name".to_owned(), Value::Text(self.name.clone()));
        fields.insert("size".to_owned(), Value::Int(self.size));
        fields.insert("hole_length".to_owned(), Value::Int(self.hole_length));
        fields.insert(
            "button_piece".to_owned(),
            Value::Text(self.button_piece.clone()),
        );
        fields.insert("button_at".to_owned(), point(self.button_at));
        fields.insert(
            "hole_piece".to_owned(),
            Value::Text(self.hole_piece.clone()),
        );
        fields.insert("hole_from".to_owned(), point(self.hole_from));
        fields.insert("hole_to".to_owned(), point(self.hole_to));
        Value::Object(fields)
    }
}

/// A length a drawing solved for: the value of an input that makes a named seam walk to what it declares.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fit {
    /// The input it varies.
    pub vary: String,
    /// The seam that decides it.
    pub seam: String,
    /// What it came to, in micrometres.
    pub value: i64,
}

impl Fit {
    /// The fit as a value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut fields = BTreeMap::new();
        fields.insert("vary".to_owned(), Value::Text(self.vary.clone()));
        fields.insert("seam".to_owned(), Value::Text(self.seam.clone()));
        fields.insert("value".to_owned(), Value::Int(self.value));
        Value::Object(fields)
    }
}

/// A reference an edit left with nowhere to go. It is shown and it blocks a release, and nothing moves it onto another edge for you.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Repair {
    /// The piece it is on.
    pub piece: String,
    /// What holds the reference: a notch, a grade point, or one end of a seam.
    pub carrier: String,
    /// What it holds, as written: an edge and a fraction of it.
    pub reference: String,
    /// The edit that orphaned it, in words.
    pub orphaned_by: String,
    /// Where it might go instead, which is empty when nothing can be suggested honestly.
    pub candidates: Vec<String>,
}

impl Repair {
    /// The task as a value.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut fields = BTreeMap::new();
        fields.insert("piece".to_owned(), Value::Text(self.piece.clone()));
        fields.insert("carrier".to_owned(), Value::Text(self.carrier.clone()));
        fields.insert("reference".to_owned(), Value::Text(self.reference.clone()));
        fields.insert(
            "orphaned_by".to_owned(),
            Value::Text(self.orphaned_by.clone()),
        );
        fields.insert(
            "candidates".to_owned(),
            Value::List(self.candidates.iter().cloned().map(Value::Text).collect()),
        );
        Value::Object(fields)
    }
}

/// One side of a seam: a stretch of a piece's sew line, in the direction the seam is walked.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SeamSide {
    /// The piece.
    pub piece: String,
    /// Where the seam starts on it.
    pub from: Point,
    /// Where it ends.
    pub to: Point,
}

/// Two stretches sewn together, with the ease declared between them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Seam {
    /// The seam's name.
    pub name: String,
    /// One side.
    pub a: SeamSide,
    /// The other side.
    pub b: SeamSide,
    /// Side A's length less side B's that is intended, in micrometres. Negative means side B is the longer.
    pub ease: i64,
}

/// A declared way of attaching a piece without a sewing span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentMethod {
    /// Fuse the piece to another piece.
    Fused,
}

impl AttachmentMethod {
    /// Resolve a method from the closed vocabulary of attachment declarations.
    #[must_use]
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "fused" => Some(Self::Fused),
            _ => None,
        }
    }

    /// The canonical declaration token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Fused => "fused",
        }
    }
}

/// A whole drawn pattern at one size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    /// The style's name.
    pub style: String,
    /// The Design's identity.
    pub design: String,
    /// The Design's revision.
    pub revision: String,
    /// The pieces.
    pub pieces: Vec<DrawnPiece>,
    /// The sewing graph: which stretches are sewn to which, and with what ease.
    pub seams: Vec<Seam>,
    /// References an edit orphaned. While any is open the drawing can be inspected and cannot be released.
    pub repairs: Vec<Repair>,
    /// What the drawing solved for, which is empty when it solved for nothing.
    pub fits: Vec<Fit>,
    /// The pockets, which is empty when it has none.
    pub pockets: Vec<Pocket>,
    /// The buttons and their holes, which is empty when it has none.
    pub buttons: Vec<ButtonPair>,
}

impl Pattern {
    /// Returns the draft's pieces in name order for inspection.
    #[must_use]
    pub fn pieces_in_name_order(&self) -> Vec<&DrawnPiece> {
        let mut pieces: Vec<_> = self.pieces.iter().collect();
        pieces.sort_by(|left, right| left.name.cmp(&right.name));
        pieces
    }
}
