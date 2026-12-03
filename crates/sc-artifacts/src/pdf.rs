//! The PDF writer for the review and print path: true scale, with a scale square, on A0 or on tiled sheets. Nothing is ever rescaled, because
//! a rescaled print is a pattern nobody drafted.
use crate::canonical::from_lowest;
use crate::notch::{notch_strokes, profile_notch_strokes, NotchGeometry};
use crate::pattern::{ButtonPair, DrawnPiece, Line, MarkKind, Pattern};
use core::fmt;
use sc_core::ontology::NotchProfileBindings;
use sc_geometry::{orientation, segment_crossing, Orientation, Point, SegmentCrossing};
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

mod button;
mod hardware;
use button::ButtonMark;
use hardware::HookBarMark;

/// The registered target this writes.
pub const PDF_TARGET: &str = "pdf-a0";
/// The writer's identity, recorded with each artifact.
pub const PDF_WRITER: &str = "stitchcad-pdf-1";
/// The scale square's side, in micrometres: 100 millimetres, to check with a ruler.
pub const SCALE_SQUARE: i64 = 100_000;

const MARGIN: i64 = 10_000;
const CLIP_BLEED: i64 = 500;
const GAP: i64 = 10_000;
const REGISTRATION: i64 = 5_000;
const DRILL_HALF_SIDE: i64 = 1_000;
const TWO_NOTICE_BOTTOM_MARGIN: i64 = 14_000;
const CAPTION_SIZE: u32 = 10;
const CAPTION_MARGIN: i64 = 1_000;
const CAPTION_ASCENT: i64 = 4_000;
const CAPTION_GAP: i64 = 3_000;
const CAPTION_SHIFT: i64 = 6_000;
const CUT_LABEL_LEADING: i64 = 4_000;
const FOLD_NOTICE: &str = "PLACE DASH-DOT GUIDE ON FOLD. DO NOT CUT.";
const ZIPPER_NOTICE: &str = "Zipper opening from filled to open square.";
const FOLD_AND_ZIPPER_NOTICE: &str =
    "Dash-dot fold, do not cut. Zipper from filled to open square.";
const ZIPPER_END_HALF_SIDE: i64 = 600;
const HOOK_AND_BAR_NOTICE: &str = "H is hook, B is bar. Arrows mark direction.";
const BUTTON_NOTICE: &str = "X is button centre. Capped line is buttonhole.";

/// The boundary shown by a profile-scoped PDF preview.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PdfPreviewContour {
    /// Show the authored cut outline and the sew line.
    #[default]
    WithAllowance,
    /// Show the sew outline as the net boundary for downstream allowance.
    Net,
    /// Show the sew line while the cut allowance decision is open.
    SewOnly,
}

impl PdfPreviewContour {
    fn boundary(self, piece: &DrawnPiece) -> &[Point] {
        match self {
            Self::WithAllowance => &piece.cut,
            Self::Net | Self::SewOnly => &piece.sew,
        }
    }
}

/// Geometry and labels on a profile-scoped PDF preview.
#[derive(Clone, Copy, Debug)]
pub struct PdfPreviewOptions<'a> {
    /// Which boundary is ready to preview.
    pub contour: PdfPreviewContour,
    /// Settings for authored marks on an included-allowance cut contour.
    pub notch_geometry: NotchGeometry,
    /// The physical scale-square dimension in the selected review units.
    pub scale_square: &'a str,
    /// The approval and qualification notice printed on each page, with an optional second line.
    pub notice: &'a str,
}

/// One side of a zipper opening in the drawing's coordinates.
#[derive(Clone, Debug)]
pub struct PdfZipperSide {
    /// The piece receiving this sewing mark.
    pub piece: String,
    /// The directed line from the opening's start to its stop.
    pub opening: Line,
}

/// Two checked sides of one declared zipper.
#[derive(Clone, Debug)]
pub struct PdfZipper {
    /// The name of this placed closure.
    pub name: String,
    /// The matching openings on the two pieces.
    pub sides: [PdfZipperSide; 2],
}

/// An attachment anchor and its direction in drawing coordinates.
#[derive(Clone, Debug)]
pub struct PdfFastenerAnchor {
    /// The piece receiving this sewing mark.
    pub piece: String,
    /// The anchor and a second point giving its direction.
    pub direction: Line,
}

/// Two placed parts of one hook and bar closure.
#[derive(Clone, Debug)]
pub struct PdfHookAndBar {
    /// The name of this placed closure.
    pub name: String,
    /// The position and direction of the hook.
    pub hook: PdfFastenerAnchor,
    /// The position and direction of the bar.
    pub bar: PdfFastenerAnchor,
}

/// Construction marks from checked cutting and sewing instructions.
#[derive(Clone, Copy, Debug)]
pub struct PdfConstruction<'a> {
    /// The named pieces and their declared fold edges.
    pub folds: &'a BTreeMap<String, Line>,
    /// Paired zipper openings with their placement identities.
    pub zippers: &'a [PdfZipper],
    /// The checked hook and bar placements.
    pub hooks_and_bars: &'a [PdfHookAndBar],
    /// The checked button and buttonhole placements in drawing coordinates.
    pub buttons: &'a [ButtonPair],
    /// The checked cutting instructions printed beneath each piece caption.
    pub cut_labels: &'a BTreeMap<String, String>,
}

/// A sheet's size, in micrometres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    /// 841 by 1189 millimetres.
    A0,
    /// 297 by 420 millimetres.
    A3,
    /// 210 by 297 millimetres.
    A4,
}

impl Sheet {
    const fn size(self) -> (i64, i64) {
        match self {
            Self::A0 => (841_000, 1_189_000),
            Self::A3 => (297_000, 420_000),
            Self::A4 => (210_000, 297_000),
        }
    }

    const fn token(self) -> &'static str {
        match self {
            Self::A0 => "a0",
            Self::A3 => "a3",
            Self::A4 => "a4",
        }
    }
}

/// How the drawing goes onto paper. Neither way rescales it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageLayout {
    /// One sheet, which must hold everything.
    Single(Sheet),
    /// As many sheets as it takes, each overlapping its neighbours by this many micrometres.
    Tiled {
        /// The sheet.
        sheet: Sheet,
        /// How far neighbouring sheets overlap, so they can be aligned and taped.
        overlap: i64,
    },
}

/// Why a file was not written. Nothing is written in that case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PdfError {
    /// The drawing does not fit the one sheet. It is refused rather than shrunk.
    DoesNotFit {
        /// The sheet.
        sheet: &'static str,
        /// The drawing's width, in micrometres.
        width: i64,
        /// The drawing's height, in micrometres.
        height: i64,
    },
    /// The overlap leaves no new area on a tiled sheet.
    BadOverlap {
        /// The overlap asked for.
        overlap: i64,
    },
    /// A piece has no cut boundary to draw.
    EmptyPiece {
        /// The piece.
        piece: String,
    },
    /// A preview has no sew boundary to draw.
    MissingSewBoundary {
        /// The piece.
        piece: String,
    },
    /// A notch with a selected shape could not be drawn.
    InvalidNotch {
        /// The piece.
        piece: String,
        /// The failed geometry requirement.
        reason: &'static str,
    },
    /// A logical notch has missing or invalid prepared settings.
    InvalidLogicalNotch {
        /// The piece.
        piece: String,
        /// The failed geometry requirement.
        reason: &'static str,
    },
    /// The cut and sew boundaries cannot preserve a declared fold.
    InvalidFold {
        /// The piece.
        piece: String,
        /// The failed geometry requirement.
        reason: &'static str,
    },
    /// A sewing mark cannot be drawn without ambiguity at its declared opening.
    InvalidZipper {
        /// The placed zipper.
        name: String,
        /// The failed geometry requirement.
        reason: &'static str,
    },
    /// A hook and bar placement cannot be represented clearly.
    InvalidHookAndBar {
        /// The placed closure.
        name: String,
        /// The failed geometry requirement.
        reason: &'static str,
    },
    /// A button or its buttonhole cannot be represented at its declared placement.
    InvalidButton {
        /// The placed button pair.
        name: String,
        /// The failed geometry requirement.
        reason: &'static str,
    },
    /// A cut label cannot be printed with the declared piece.
    InvalidCutLabel {
        /// The piece receiving the checked label.
        piece: String,
    },
}

impl fmt::Display for PdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DoesNotFit { sheet, width, height } => write!(
                f,
                "a drawing {width} by {height} micrometres does not fit one {sheet} sheet, and it is never rescaled. Tile it instead"
            ),
            Self::BadOverlap { overlap } => write!(f, "an overlap of {overlap} micrometres leaves a tiled sheet nothing new"),
            Self::EmptyPiece { piece } => write!(f, "piece {piece} has no cut boundary"),
            Self::MissingSewBoundary { piece } => write!(f, "piece {piece} has no sew boundary"),
            Self::InvalidNotch { piece, reason }
            | Self::InvalidLogicalNotch { piece, reason }
            | Self::InvalidFold { piece, reason } => {
                write!(f, "piece {piece}: {reason}")
            }
            Self::InvalidZipper { name, reason } => write!(f, "zipper {name}: {reason}"),
            Self::InvalidHookAndBar { name, reason } => write!(f, "hook and bar {name}: {reason}"),
            Self::InvalidButton { name, reason } => write!(f, "button pair {name}: {reason}"),
            Self::InvalidCutLabel { piece } => write!(f, "piece {piece} needs a printable ASCII cut label"),
        }
    }
}

impl std::error::Error for PdfError {}

/// A written file and the record that travels with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfArtifact {
    /// The file.
    pub bytes: Vec<u8>,
    /// The record, as canonical text.
    pub record: String,
    /// How many sheets it takes.
    pub sheets: usize,
}

// Whole micrometres as points, exactly as a fraction of 25400/72, written to four places: under 0.04 micrometres of rounding.
fn points(micrometres: i64) -> String {
    let tenths = i128::from(micrometres) * 72 * 10_000;
    let rounded = (tenths * 2 + 25_400).div_euclid(50_800);
    let sign = if rounded < 0 { "-" } else { "" };
    let magnitude = rounded.unsigned_abs();
    format!("{sign}{}.{:04}", magnitude / 10_000, magnitude % 10_000)
}

fn escaped(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .flat_map(|c| match c {
            '(' | ')' | '\\' => vec!['\\', c],
            other if other.is_ascii() => vec![other],
            _ => vec!['?'],
        })
        .collect()
}

struct Placed<'a> {
    piece: &'a PreparedPiece<'a>,
    // Moves the piece's own coordinates onto the drawing, whose origin is its lower left.
    dx: i64,
    dy: i64,
}

enum PreviewMark {
    Notch(Line),
    Drill(Point),
}

struct Caption {
    text: String,
    origin: (i64, i64),
}

impl Caption {
    fn new(
        piece: &DrawnPiece,
        style: &str,
        contour: PdfPreviewContour,
        bounds: &mut (i64, i64, i64, i64),
        annotations: &PieceAnnotations,
    ) -> Self {
        let cut_label = annotations.cut_label.as_deref();
        let text = format!(
            "{} {} of {style}, cut {}",
            piece.name, piece.size, piece.quantity
        );
        let detail_width = cut_label.map_or(0, |label| (caption_width(label) * 8 + 9) / 10);
        let width = caption_width(&text).max(detail_width);
        let depth = if cut_label.is_some() {
            CUT_LABEL_LEADING
        } else {
            0
        };
        let anchor = piece.grain.from;
        let authored_anchor = cut_label
            .and_then(|_| piece.labels.first())
            .map(|text| text.at);
        let candidates = std::iter::once((anchor.x() + 2_000, anchor.y()))
            .chain(authored_anchor.map(|at| (at.x() + 2_000, at.y())))
            .chain(std::iter::once((
                anchor.x() + 2_000,
                (bounds.1 + bounds.3) / 2,
            )));
        // A short shift keeps a caption clear when its anchor lies on a line.
        let origin = candidates
            .flat_map(|(x, y)| [(x, y), (x, y - CAPTION_SHIFT), (x, y + CAPTION_SHIFT)])
            .find(|&(x, y)| {
                let area = (
                    x - CAPTION_MARGIN,
                    y - CAPTION_MARGIN - depth,
                    x + width + CAPTION_MARGIN,
                    y + CAPTION_ASCENT,
                );
                area.0 >= bounds.0
                    && area.1 >= bounds.1
                    && area.2 <= bounds.2
                    && area.3 <= bounds.3
                    && !caption_touches(contour.boundary(piece), area)
                    && !caption_touches(&[piece.grain.from, piece.grain.to], area)
                    && piece
                        .internal
                        .iter()
                        .all(|line| !caption_touches(&[line.from, line.to], area))
                    && annotations
                        .hooks_and_bars
                        .iter()
                        .all(|mark| !mark.touches(area))
                    && annotations.buttons.iter().all(|mark| !mark.touches(area))
                    && (contour != PdfPreviewContour::WithAllowance
                        || !caption_touches(&piece.sew, area))
            });
        let origin = origin.unwrap_or_else(|| {
            let origin = (bounds.0 + CAPTION_MARGIN, bounds.3 + CAPTION_GAP + depth);
            bounds.2 = bounds.2.max(origin.0 + width + CAPTION_MARGIN);
            bounds.3 = origin.1 + CAPTION_ASCENT;
            origin
        });
        Self { text, origin }
    }
}

// For the emitted Helvetica glyphs, common small letters and digits use at most
// 0.6 em. Reserve a full em for wider glyphs. The PDF escapes do not print.
fn caption_width(text: &str) -> i64 {
    let tenths_of_an_em: i64 = text
        .chars()
        .filter(|glyph| !glyph.is_control())
        .map(|glyph| match glyph {
            'm' | 'w' => 10,
            'a'..='z' | '0'..='9' | ' ' | ',' | '.' | '_' | '-' => 6,
            _ => 10,
        })
        .sum();
    // At 10 points, 353 micrometres rounds one tenth of an em upward.
    tenths_of_an_em * 353
}

fn caption_touches(boundary: &[Point], area: (i64, i64, i64, i64)) -> bool {
    let (left, bottom, right, top) = area;
    let [Ok(a), Ok(b), Ok(c), Ok(d)] = [
        Point::new(left, bottom),
        Point::new(left, top),
        Point::new(right, top),
        Point::new(right, bottom),
    ] else {
        return true;
    };
    boundary
        .iter()
        .zip(boundary.iter().cycle().skip(1))
        .any(|(&start, &end)| {
            ((left..=right).contains(&start.x()) && (bottom..=top).contains(&start.y()))
                || [(a, b), (b, c), (c, d), (d, a)]
                    .into_iter()
                    .any(|(from, to)| {
                        segment_crossing(start, end, from, to) != SegmentCrossing::Apart
                    })
        })
}

struct PreparedPiece<'a> {
    drawing: &'a DrawnPiece,
    marks: Vec<PreviewMark>,
    bounds: (i64, i64, i64, i64),
    caption: Caption,
    folds: Option<FoldPaths>,
    annotations: PieceAnnotations,
}

struct PieceAnnotations {
    zipper_openings: Vec<Line>,
    hooks_and_bars: Vec<HookBarMark>,
    buttons: Vec<ButtonMark>,
    cut_label: Option<String>,
}

struct FoldPath {
    guide: Line,
    remainder: Vec<Point>,
}

impl FoldPath {
    fn find(boundary: &[Point], fold: Line) -> Option<Self> {
        let mut sides = boundary
            .iter()
            .map(|&at| orientation(fold.from, fold.to, at));
        let side = sides.find(|&side| side != Orientation::Collinear)?;
        if sides.any(|other| other != Orientation::Collinear && other != side) {
            return None;
        }
        let on_fold = |at| orientation(fold.from, fold.to, at) == Orientation::Collinear;
        let count = boundary.len();
        let first = boundary
            .iter()
            .cycle()
            .skip(count - 1)
            .zip(boundary)
            .position(|(&previous, &at)| !on_fold(previous) && on_fold(at))?;
        let run = boundary
            .iter()
            .copied()
            .cycle()
            .skip(first)
            .take(count)
            .take_while(|&at| on_fold(at))
            .collect::<Vec<_>>();
        if run.len() < 2 || run.len() != boundary.iter().filter(|&&at| on_fold(at)).count() {
            return None;
        }
        let coordinate = |at: Point| {
            if fold.from.x() == fold.to.x() {
                at.y()
            } else {
                at.x()
            }
        };
        let (from, to) = (*run.first()?, *run.last()?);
        let increasing = coordinate(from) < coordinate(to);
        if !run.iter().zip(run.iter().skip(1)).all(|(&a, &b)| {
            let (a, b) = (coordinate(a), coordinate(b));
            if increasing {
                a < b
            } else {
                a > b
            }
        }) {
            return None;
        }
        // Walk from the fold's end back to its start, keeping both corners.
        let remainder = boundary
            .iter()
            .copied()
            .cycle()
            .skip(first + run.len() - 1)
            .take(count - run.len() + 2)
            .collect();
        Some(Self {
            guide: Line { from, to },
            remainder,
        })
    }
}

struct FoldPaths {
    cut: FoldPath,
    sew: FoldPath,
}

impl FoldPaths {
    fn check(drawing: &DrawnPiece, fold: Line, marks: &[PreviewMark]) -> Result<Self, PdfError> {
        let invalid = |reason| PdfError::InvalidFold {
            piece: drawing.name.clone(),
            reason,
        };
        let sew = FoldPath::find(&drawing.sew, fold)
            .ok_or_else(|| invalid("the fold is not one straight run on the sew boundary"))?;
        let source = sew.guide;
        if !((source.from == fold.from && source.to == fold.to)
            || (source.from == fold.to && source.to == fold.from))
        {
            return Err(invalid(
                "the named fold must span the whole sew boundary run",
            ));
        }
        let cut = FoldPath::find(&drawing.cut, fold)
            .ok_or_else(|| invalid("the fold is not one straight run on the cut boundary"))?;
        let guide = cut.guide;
        let spans = |at: Point| {
            (guide.from.x().min(guide.to.x())..=guide.from.x().max(guide.to.x())).contains(&at.x())
                && (guide.from.y().min(guide.to.y())..=guide.from.y().max(guide.to.y()))
                    .contains(&at.y())
        };
        if !spans(fold.from) || !spans(fold.to) {
            return Err(invalid(
                "the cut boundary fold does not cover the named edge",
            ));
        }
        if marks.iter().any(|mark| {
            matches!(mark, PreviewMark::Notch(line) if segment_crossing(guide.from, guide.to, line.from, line.to) != SegmentCrossing::Apart)
        }) {
            return Err(invalid("a cut notch touches the fold guide"));
        }
        Ok(Self { cut, sew })
    }
}

impl<'a> PreparedPiece<'a> {
    fn new(
        drawing: &'a DrawnPiece,
        style: &str,
        contour: PdfPreviewContour,
        geometry: NotchGeometry,
        logical_notches: Option<&BTreeMap<NotchProfileBindings, NotchGeometry>>,
        fold: Option<Line>,
        annotations: PieceAnnotations,
    ) -> Result<Self, PdfError> {
        let mut marks = Vec::new();
        let invalid = |reason| PdfError::InvalidNotch {
            piece: drawing.name.clone(),
            reason,
        };
        let mut draws_logical_mark = false;
        for mark in &drawing.marks {
            match mark.kind {
                MarkKind::Drill => {
                    if !annotations.buttons.iter().any(
                        |button| matches!(button, ButtonMark::Centre { at, .. } if *at == mark.at),
                    ) {
                        marks.push(PreviewMark::Drill(mark.at));
                    }
                }
                kind if contour == PdfPreviewContour::WithAllowance => {
                    let strokes = match kind {
                        MarkKind::ProfileNotch(bindings) => {
                            let strokes = profile_notch_strokes(mark, bindings, logical_notches)
                                .map_err(|reason| PdfError::InvalidLogicalNotch {
                                    piece: drawing.name.clone(),
                                    reason,
                                })?;
                            draws_logical_mark |= strokes.iter().any(Option::is_some);
                            strokes
                        }
                        _ => notch_strokes(mark, geometry).map_err(invalid)?,
                    };
                    marks.extend(strokes.into_iter().flatten().map(PreviewMark::Notch));
                }
                _ => {}
            }
        }
        let include_details = contour != PdfPreviewContour::WithAllowance
            || draws_logical_mark
            || matches!(
                geometry,
                NotchGeometry::Slit { .. } | NotchGeometry::V { .. }
            );
        let mut bounds = bounds(drawing, contour, include_details, &marks);
        let folds = fold
            .map(|fold| FoldPaths::check(drawing, fold, &marks))
            .transpose()?;
        let caption = Caption::new(drawing, style, contour, &mut bounds, &annotations);
        Ok(Self {
            drawing,
            marks,
            bounds,
            caption,
            folds,
            annotations,
        })
    }
}

fn bounds(
    piece: &DrawnPiece,
    contour: PdfPreviewContour,
    include_details: bool,
    marks: &[PreviewMark],
) -> (i64, i64, i64, i64) {
    let (mut low_x, mut low_y, mut high_x, mut high_y) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
    let mut include = |at: Point, margin: i64| {
        low_x = low_x.min(at.x() - margin);
        low_y = low_y.min(at.y() - margin);
        high_x = high_x.max(at.x() + margin);
        high_y = high_y.max(at.y() + margin);
    };
    for &at in contour.boundary(piece) {
        include(at, 0);
    }
    if include_details {
        for line in std::iter::once(&piece.grain).chain(&piece.internal) {
            include(line.from, 0);
            include(line.to, 0);
        }
        for mark in marks {
            match mark {
                PreviewMark::Drill(at) => include(*at, DRILL_HALF_SIDE),
                PreviewMark::Notch(line) => {
                    include(line.from, 0);
                    include(line.to, 0);
                }
            }
        }
    }
    (low_x, low_y, high_x, high_y)
}

// Lays pieces in rows in canonical order, with the scale square first. Returns the pieces and the drawing's size.
fn lay_out<'a>(pieces: &'a [PreparedPiece<'a>], row_width: i64) -> (Vec<Placed<'a>>, i64, i64) {
    let mut placed = Vec::with_capacity(pieces.len());
    let (mut x, mut y, mut row_height, mut width) =
        (SCALE_SQUARE + GAP, 0, SCALE_SQUARE, SCALE_SQUARE);
    for piece in pieces {
        let (low_x, low_y, high_x, high_y) = piece.bounds;
        let (w, h) = (high_x - low_x, high_y - low_y);
        if x > 0 && x + w > row_width {
            y += row_height + GAP;
            x = 0;
            row_height = 0;
        }
        placed.push(Placed {
            piece,
            dx: x - low_x,
            dy: y - low_y,
        });
        width = width.max(x + w);
        x += w + GAP;
        row_height = row_height.max(h);
    }
    (placed, width, y + row_height)
}

fn path(out: &mut String, at: &[Point], dx: i64, dy: i64, closed: bool) {
    for (index, point) in at.iter().enumerate() {
        let verb = if index == 0 { "m" } else { "l" };
        let _ = writeln!(
            out,
            "{} {} {verb}",
            points(point.x() + dx),
            points(point.y() + dy)
        );
    }
    out.push_str(if closed { "s\n" } else { "S\n" });
}

fn draw_line(out: &mut String, line: Line, dx: i64, dy: i64) {
    path(out, &[line.from, line.to], dx, dy, false);
}

fn label(out: &mut String, x: i64, y: i64, size: u32, text: &str) {
    let _ = writeln!(
        out,
        "BT /F1 {size} Tf {} {} Td ({}) Tj ET",
        points(x),
        points(y),
        escaped(text)
    );
}

fn square(out: &mut String, x: i64, y: i64, side: i64) {
    let _ = writeln!(
        out,
        "{} {} {} {} re S",
        points(x),
        points(y),
        points(side),
        points(side)
    );
}

// The whole drawing, in the drawing's own coordinates. Sheets shift it into place.
fn drawing(placed: &[Placed<'_>], scale_label: &str, contour: PdfPreviewContour) -> String {
    let mut out = String::new();
    out.push_str("0.25 w\n0 G\n");
    square(&mut out, 0, 0, SCALE_SQUARE);
    label(&mut out, 5_000, 5_000, 10, scale_label);
    for item in placed {
        let piece = item.piece.drawing;
        let (dx, dy) = (item.dx, item.dy);
        if contour != PdfPreviewContour::SewOnly {
            out.push_str("0.5 w\n");
            if let Some(folds) = &item.piece.folds {
                path(&mut out, &folds.cut.remainder, dx, dy, false);
            } else {
                // The canonical first point, so the file is stable under rotation of the contour.
                path(
                    &mut out,
                    &from_lowest(contour.boundary(piece)),
                    dx,
                    dy,
                    true,
                );
            }
        }
        out.push_str("0.25 w\n");
        if contour != PdfPreviewContour::Net {
            out.push_str("[3 2] 0 d\n");
            if let Some(folds) = &item.piece.folds {
                path(&mut out, &folds.sew.remainder, dx, dy, false);
                out.push_str("[8 3 2 3] 0 d\n");
                draw_line(&mut out, folds.cut.guide, dx, dy);
            } else {
                path(&mut out, &from_lowest(&piece.sew), dx, dy, true);
            }
            out.push_str("[] 0 d\n");
        }
        draw_line(&mut out, piece.grain, dx, dy);
        for line in &piece.internal {
            if !item
                .piece
                .annotations
                .buttons
                .iter()
                .any(|button| matches!(button, ButtonMark::Hole { opening, .. } if opening == line))
            {
                draw_line(&mut out, *line, dx, dy);
            }
        }
        for mark in &item.piece.marks {
            match mark {
                PreviewMark::Notch(line) => draw_line(&mut out, *line, dx, dy),
                PreviewMark::Drill(at) => square(
                    &mut out,
                    at.x() + dx - DRILL_HALF_SIDE,
                    at.y() + dy - DRILL_HALF_SIDE,
                    2 * DRILL_HALF_SIDE,
                ),
            }
        }
        for &opening in &item.piece.annotations.zipper_openings {
            draw_zipper(&mut out, opening, dx, dy);
        }
        for mark in &item.piece.annotations.hooks_and_bars {
            mark.draw(&mut out, dx, dy);
        }
        for mark in &item.piece.annotations.buttons {
            mark.draw(&mut out, dx, dy);
        }
        let caption = &item.piece.caption;
        label(
            &mut out,
            caption.origin.0 + dx,
            caption.origin.1 + dy,
            CAPTION_SIZE,
            &caption.text,
        );
        if let Some(cut_label) = &item.piece.annotations.cut_label {
            label(
                &mut out,
                caption.origin.0 + dx,
                caption.origin.1 + dy - CUT_LABEL_LEADING,
                8,
                cut_label,
            );
        } else {
            for text in &piece.labels {
                label(&mut out, text.at.x() + dx, text.at.y() + dy, 8, &text.text);
            }
        }
    }
    out
}

fn draw_zipper(out: &mut String, opening: Line, dx: i64, dy: i64) {
    let half = ZIPPER_END_HALF_SIDE;
    out.push_str("q\n0.1 0.32 0.6 RG\n0.1 0.32 0.6 rg\n0.6 w\n[1 2] 0 d\n");
    draw_line(out, opening, dx, dy);
    out.push_str("[] 0 d\n");
    let _ = writeln!(
        out,
        "{} {} {} {} re f",
        points(opening.from.x() + dx - half),
        points(opening.from.y() + dy - half),
        points(2 * half),
        points(2 * half)
    );
    square(
        out,
        opening.to.x() + dx - half,
        opening.to.y() + dy - half,
        2 * half,
    );
    out.push_str("Q\n");
}

// One sheet's content: the drawing moved into place and clipped to the printable area, with marks to align it by.
fn sheet_content(
    picture: &str,
    offset: (i64, i64),
    sheet: (i64, i64),
    page: Option<(usize, usize, usize, usize)>,
    notice: Option<(&str, &str)>,
    bottom_margin: i64,
    construction_notices: [Option<&str>; 2],
) -> String {
    let (width, height) = sheet;
    let mut out = String::new();
    out.push_str("q\n");
    // Keep strokes centred on the drawing boundary visible when a renderer snaps them to pixels.
    // Registration and drawing placement still use the nominal margins.
    let _ = writeln!(
        out,
        "{} {} {} {} re W n",
        points(MARGIN - CLIP_BLEED),
        points(bottom_margin - CLIP_BLEED),
        points(width - 2 * MARGIN + 2 * CLIP_BLEED),
        points(height - MARGIN - bottom_margin + 2 * CLIP_BLEED)
    );
    let _ = writeln!(
        out,
        "1 0 0 1 {} {} cm",
        points(MARGIN - offset.0),
        points(bottom_margin - offset.1)
    );
    out.push_str(picture);
    out.push_str("Q\n");
    if let Some((number, total, row, column)) = page {
        // Registration marks at the printable corners, which neighbouring sheets share within their overlap.
        out.push_str("0.25 w\n0 G\n");
        for (x, y) in [
            (MARGIN, bottom_margin),
            (width - MARGIN, bottom_margin),
            (width - MARGIN, height - MARGIN),
            (MARGIN, height - MARGIN),
        ] {
            let (near_x, near_y) = (x - REGISTRATION, y - REGISTRATION);
            let _ = writeln!(
                out,
                "{} {} m {} {} l S",
                points(near_x),
                points(y),
                points(x + REGISTRATION),
                points(y)
            );
            let _ = writeln!(
                out,
                "{} {} m {} {} l S",
                points(x),
                points(near_y),
                points(x),
                points(y + REGISTRATION)
            );
        }
        let _ = writeln!(
            out,
            "BT /F1 8 Tf {} {} Td (sheet {number} of {total}, row {row}, column {column}) Tj ET",
            points(MARGIN + 2_000),
            points(height - MARGIN + 1_000)
        );
    }
    if let Some((notice, extra)) = notice {
        if !extra.is_empty() {
            label(&mut out, MARGIN + 10_000, 10_000, 8, extra);
        }
        label(&mut out, MARGIN + 10_000, 6_000, 8, notice);
    }
    for (offset, notice) in [1_000, 5_000].into_iter().zip(construction_notices) {
        if let Some(notice) = notice {
            label(
                &mut out,
                width - MARGIN - caption_width(notice),
                height - MARGIN + offset,
                8,
                notice,
            );
        }
    }
    out
}

fn assemble(contents: &[String], sheet: (i64, i64)) -> Vec<u8> {
    // Objects: 1 catalog, 2 page tree, 3 font, then a page and its content for each sheet.
    let count = contents.len();
    let mut objects: Vec<Vec<u8>> = Vec::with_capacity(3 + 2 * count);
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..count).map(|at| format!("{} 0 R", 4 + at * 2)).collect();
    objects.push(
        format!(
            "<< /Type /Pages /Kids [{}] /Count {count} >>",
            kids.join(" ")
        )
        .into_bytes(),
    );
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec());
    for (at, content) in contents.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                points(sheet.0),
                points(sheet.1),
                5 + at * 2
            )
            .into_bytes(),
        );
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{content}endstream",
                content.len()
            )
            .into_bytes(),
        );
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (at, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", at + 1).as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let table = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    out
}

fn record(
    pattern: &Pattern,
    layout: PageLayout,
    sheets: usize,
    dimensions: (i64, i64),
    turned: bool,
    pieces: &[PreparedPiece<'_>],
    construction: PdfConstruction<'_>,
) -> String {
    let PdfConstruction {
        zippers,
        hooks_and_bars,
        buttons,
        cut_labels,
        ..
    } = construction;
    let (width, height) = dimensions;
    let text = |value: &str| Value::Text(value.to_owned());
    let (sheet, overlap) = match layout {
        PageLayout::Single(sheet) => (sheet, 0),
        PageLayout::Tiled { sheet, overlap } => (sheet, overlap),
    };
    let mut fields = BTreeMap::new();
    fields.insert("target".to_owned(), text(PDF_TARGET));
    fields.insert("writer".to_owned(), text(PDF_WRITER));
    fields.insert("unit".to_owned(), text("point"));
    fields.insert("scale".to_owned(), text("true_scale_never_rescaled"));
    fields.insert("sheet".to_owned(), text(sheet.token()));
    fields.insert(
        "orientation".to_owned(),
        text(if turned { "landscape" } else { "portrait" }),
    );
    fields.insert(
        "sheets".to_owned(),
        Value::Int(i64::try_from(sheets).unwrap_or(i64::MAX)),
    );
    fields.insert("overlap_um".to_owned(), Value::Int(overlap));
    fields.insert("drawing_width_um".to_owned(), Value::Int(width));
    fields.insert("drawing_height_um".to_owned(), Value::Int(height));
    fields.insert("scale_square_um".to_owned(), Value::Int(SCALE_SQUARE));
    fields.insert("coordinate_quantum".to_owned(), text("0.0001_point"));
    fields.insert("design".to_owned(), text(&pattern.design));
    fields.insert("design_revision".to_owned(), text(&pattern.revision));
    fields.insert("approval".to_owned(), text("unapproved"));
    let at = |point: Point| Value::List(vec![Value::Int(point.x()), Value::Int(point.y())]);
    let guides = pieces
        .iter()
        .filter_map(|piece| {
            let fold = piece.folds.as_ref()?.cut.guide;
            Some((
                piece.drawing.name.clone(),
                Value::List(vec![at(fold.from), at(fold.to)]),
            ))
        })
        .collect::<BTreeMap<_, _>>();
    if !guides.is_empty() {
        fields.insert("fold_guides_um".to_owned(), Value::Object(guides));
    }
    if !zippers.is_empty() {
        let zipper_openings = zippers
            .iter()
            .map(|zipper| {
                let side = |side: &PdfZipperSide| {
                    Value::Object(BTreeMap::from([
                        ("piece".to_owned(), text(&side.piece)),
                        ("from".to_owned(), at(side.opening.from)),
                        ("to".to_owned(), at(side.opening.to)),
                    ]))
                };
                let [a, b] = &zipper.sides;
                (
                    zipper.name.clone(),
                    Value::Object(BTreeMap::from([
                        ("a".to_owned(), side(a)),
                        ("b".to_owned(), side(b)),
                    ])),
                )
            })
            .collect();
        fields.insert(
            "zipper_openings_um".to_owned(),
            Value::Object(zipper_openings),
        );
    }
    if !hooks_and_bars.is_empty() {
        let anchors = hooks_and_bars
            .iter()
            .map(|hardware| {
                let anchor = |anchor: &PdfFastenerAnchor| {
                    Value::Object(BTreeMap::from([
                        ("piece".to_owned(), text(&anchor.piece)),
                        ("at_um".to_owned(), at(anchor.direction.from)),
                        ("toward_um".to_owned(), at(anchor.direction.to)),
                    ]))
                };
                (
                    hardware.name.clone(),
                    Value::Object(BTreeMap::from([
                        ("hook".to_owned(), anchor(&hardware.hook)),
                        ("bar".to_owned(), anchor(&hardware.bar)),
                    ])),
                )
            })
            .collect();
        fields.insert("hook_and_bar_um".to_owned(), Value::Object(anchors));
    }
    if !buttons.is_empty() {
        let placements = buttons
            .iter()
            .map(|pair| {
                let button = Value::Object(BTreeMap::from([
                    ("piece".to_owned(), text(&pair.button_piece)),
                    ("at".to_owned(), at(pair.button_at)),
                ]));
                let hole = Value::Object(BTreeMap::from([
                    ("piece".to_owned(), text(&pair.hole_piece)),
                    ("from".to_owned(), at(pair.hole_from)),
                    ("to".to_owned(), at(pair.hole_to)),
                ]));
                (
                    pair.name.clone(),
                    Value::Object(BTreeMap::from([
                        ("button".to_owned(), button),
                        ("buttonhole".to_owned(), hole),
                    ])),
                )
            })
            .collect();
        fields.insert("button_pairs_um".to_owned(), Value::Object(placements));
    }
    if !cut_labels.is_empty() {
        fields.insert(
            "cut_labels".to_owned(),
            Value::Object(
                cut_labels
                    .iter()
                    .map(|(piece, label)| (piece.clone(), text(label)))
                    .collect(),
            ),
        );
    }
    Value::Object(fields).to_text()
}

/// Writes the pattern at true scale, with a scale square.
///
/// # Errors
/// See [`PdfError`]. A drawing that fits one sheet neither upright nor on its side is refused and never shrunk.
pub fn write_pdf(pattern: &Pattern, layout: PageLayout) -> Result<PdfArtifact, PdfError> {
    write_pdf_artifact(pattern, layout, None, None, None)
}

/// Writes a true-scale review PDF with its selected contour, scale label and page notice.
///
/// # Errors
/// Refuses invalid layouts, an invalid notch shape or a missing selected contour.
pub fn write_pdf_preview(
    pattern: &Pattern,
    layout: PageLayout,
    options: PdfPreviewOptions<'_>,
) -> Result<PdfArtifact, PdfError> {
    write_pdf_artifact(pattern, layout, Some(options), None, None)
}

/// Writes a true-scale preview with prepared settings for each emitted logical notch.
///
/// # Errors
/// Refuses missing settings for an emitted logical notch, invalid geometry or layout.
pub fn write_pdf_preview_with_logical_notches(
    pattern: &Pattern,
    layout: PageLayout,
    options: PdfPreviewOptions<'_>,
    logical_notches: &BTreeMap<NotchProfileBindings, NotchGeometry>,
) -> Result<PdfArtifact, PdfError> {
    write_pdf_artifact(pattern, layout, Some(options), Some(logical_notches), None)
}

/// Writes a full-cut, true-scale PDF with open cut paths and guides at declared folds.
/// # Errors
/// Refuses a fold that does not agree with the drawn cut and sew boundaries.
pub fn write_pdf_with_folds(
    pattern: &Pattern,
    layout: PageLayout,
    options: PdfPreviewOptions<'_>,
    logical_notches: Option<&BTreeMap<NotchProfileBindings, NotchGeometry>>,
    folds: &BTreeMap<String, Line>,
) -> Result<PdfArtifact, PdfError> {
    write_pdf_with_construction(
        pattern,
        layout,
        options,
        logical_notches,
        PdfConstruction {
            folds,
            zippers: &[],
            hooks_and_bars: &[],
            buttons: &[],
            cut_labels: &BTreeMap::new(),
        },
    )
}

/// Writes a full-cut, true-scale PDF with declared folds, sewing marks and cut labels.
/// # Errors
/// Refuses a declared placement that does not agree with the drawn cut and sew boundaries.
pub fn write_pdf_with_construction(
    pattern: &Pattern,
    layout: PageLayout,
    options: PdfPreviewOptions<'_>,
    logical_notches: Option<&BTreeMap<NotchProfileBindings, NotchGeometry>>,
    construction: PdfConstruction<'_>,
) -> Result<PdfArtifact, PdfError> {
    let PdfConstruction {
        folds,
        zippers,
        hooks_and_bars,
        buttons,
        cut_labels,
    } = construction;
    if let Some(piece) = folds.keys().find(|&name| {
        options.contour != PdfPreviewContour::WithAllowance
            || !pattern.pieces.iter().any(|piece| piece.name == *name)
    }) {
        return Err(PdfError::InvalidFold {
            piece: piece.clone(),
            reason: "a fold guide needs the full cut contour of a drawn piece",
        });
    }
    let mut names = BTreeSet::new();
    for zipper in zippers {
        if zipper.name.trim().is_empty() || !names.insert(&zipper.name) {
            return Err(PdfError::InvalidZipper {
                name: zipper.name.clone(),
                reason: "a placed zipper needs a distinct name",
            });
        }
        check_zipper(pattern, options.contour, zipper)?;
    }
    for hardware in hooks_and_bars {
        if options.contour != PdfPreviewContour::WithAllowance
            || hardware.name.trim().is_empty()
            || !names.insert(&hardware.name)
            || [&hardware.hook, &hardware.bar].iter().any(|anchor| {
                !pattern
                    .pieces
                    .iter()
                    .any(|piece| piece.name == anchor.piece)
            })
        {
            return Err(PdfError::InvalidHookAndBar {
                name: hardware.name.clone(),
                reason: "a named hook and bar needs the full cut contours of its pieces",
            });
        }
    }
    for pair in buttons {
        if options.contour != PdfPreviewContour::WithAllowance
            || pair.name.trim().is_empty()
            || !names.insert(&pair.name)
            || [&pair.button_piece, &pair.hole_piece]
                .iter()
                .any(|name| !pattern.pieces.iter().any(|piece| &piece.name == *name))
        {
            return Err(PdfError::InvalidButton {
                name: pair.name.clone(),
                reason: "a named button pair needs the full cut contours of its pieces",
            });
        }
    }
    for (piece, label) in cut_labels {
        if !pattern.pieces.iter().any(|drawn| drawn.name == *piece)
            || label.trim().is_empty()
            || !label
                .chars()
                .all(|character| character.is_ascii() && !character.is_control())
        {
            return Err(PdfError::InvalidCutLabel {
                piece: piece.clone(),
            });
        }
    }
    write_pdf_artifact(
        pattern,
        layout,
        Some(options),
        logical_notches,
        Some(construction),
    )
}

fn check_zipper(
    pattern: &Pattern,
    contour: PdfPreviewContour,
    zipper: &PdfZipper,
) -> Result<(), PdfError> {
    let invalid = |reason| PdfError::InvalidZipper {
        name: zipper.name.clone(),
        reason,
    };
    let [a, b] = &zipper.sides;
    if contour != PdfPreviewContour::WithAllowance || a.piece == b.piece {
        return Err(invalid(
            "a zipper needs the full cut contours of two pieces",
        ));
    }
    for side in &zipper.sides {
        let piece = pattern
            .pieces
            .iter()
            .find(|piece| piece.name == side.piece)
            .ok_or_else(|| invalid("a zipper names a missing piece"))?;
        let Line { from, to } = side.opening;
        let follows_sew = from != to
            && crate::stretch(&piece.sew, from, to).is_some_and(|walked| {
                walked
                    .iter()
                    .all(|&point| orientation(from, to, point) == Orientation::Collinear)
            });
        if !follows_sew {
            return Err(invalid("the zipper opening must follow the sew boundary"));
        }
        if piece
            .cut
            .iter()
            .zip(piece.cut.iter().cycle().skip(1))
            .any(|(&a, &b)| segment_crossing(from, to, a, b) != SegmentCrossing::Apart)
            || [from, to].iter().any(|at| {
                let half = ZIPPER_END_HALF_SIDE + 150;
                caption_touches(
                    &piece.cut,
                    (at.x() - half, at.y() - half, at.x() + half, at.y() + half),
                )
            })
        {
            return Err(invalid(
                "the zipper sewing marks must clear the cut outline",
            ));
        }
    }
    Ok(())
}

fn write_pdf_artifact(
    pattern: &Pattern,
    layout: PageLayout,
    options: Option<PdfPreviewOptions<'_>>,
    logical_notches: Option<&BTreeMap<NotchProfileBindings, NotchGeometry>>,
    construction: Option<PdfConstruction<'_>>,
) -> Result<PdfArtifact, PdfError> {
    let empty_folds = BTreeMap::new();
    let empty_labels = BTreeMap::new();
    let construction = construction.unwrap_or(PdfConstruction {
        folds: &empty_folds,
        zippers: &[],
        hooks_and_bars: &[],
        buttons: &[],
        cut_labels: &empty_labels,
    });
    let PdfConstruction {
        folds,
        zippers,
        hooks_and_bars,
        buttons,
        cut_labels,
    } = construction;
    let contour = options.map_or(PdfPreviewContour::WithAllowance, |options| options.contour);
    let geometry = options.map_or(NotchGeometry::Authored, |options| options.notch_geometry);
    let notice = options.map(|options| {
        options
            .notice
            .split_once('\n')
            .unwrap_or((options.notice, ""))
    });
    let bottom_margin = if notice.is_some_and(|(_, extra)| !extra.is_empty()) {
        TWO_NOTICE_BOTTOM_MARGIN
    } else {
        MARGIN
    };
    let mut pieces: Vec<&DrawnPiece> = pattern.pieces.iter().collect();
    pieces.sort_by(|a, b| (&a.name, &a.size).cmp(&(&b.name, &b.size)));
    if let Some(piece) = pieces
        .iter()
        .find(|piece| contour.boundary(piece).len() < 3)
    {
        let piece = piece.name.clone();
        return Err(match contour {
            PdfPreviewContour::WithAllowance => PdfError::EmptyPiece { piece },
            PdfPreviewContour::Net | PdfPreviewContour::SewOnly => {
                PdfError::MissingSewBoundary { piece }
            }
        });
    }
    let pieces = pieces
        .into_iter()
        .map(|piece| {
            let mut marks = Vec::new();
            for hardware in hooks_and_bars {
                for (role, anchor) in [("H", &hardware.hook), ("B", &hardware.bar)] {
                    if anchor.piece == piece.name {
                        marks.push(HookBarMark::check(
                            &hardware.name,
                            piece,
                            anchor,
                            role,
                            &marks,
                        )?);
                    }
                }
            }
            let annotations = PieceAnnotations {
                zipper_openings: zippers
                    .iter()
                    .flat_map(|zipper| &zipper.sides)
                    .filter(|side| side.piece == piece.name)
                    .map(|side| side.opening)
                    .collect(),
                buttons: ButtonMark::for_piece(piece, buttons, &marks)?,
                hooks_and_bars: marks,
                cut_label: cut_labels.get(&piece.name).cloned(),
            };
            PreparedPiece::new(
                piece,
                &pattern.style,
                contour,
                geometry,
                logical_notches,
                folds.get(&piece.name).copied(),
                annotations,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (sheet, overlap) = match layout {
        PageLayout::Single(sheet) => (sheet, 0),
        PageLayout::Tiled { sheet, overlap } => (sheet, overlap),
    };
    let portrait = sheet.size();
    let (usable_x, usable_y) = (portrait.0 - 2 * MARGIN, portrait.1 - MARGIN - bottom_margin);
    let (placed, width, height, size) = match layout {
        PageLayout::Single(_) => {
            // A sheet turned on its side is the same sheet at the same scale, so that is tried before refusing.
            let upright = lay_out(&pieces, usable_x);
            if upright.1 <= usable_x && upright.2 <= usable_y {
                (upright.0, upright.1, upright.2, portrait)
            } else {
                let turned_width = portrait.1 - 2 * MARGIN;
                let turned_height = portrait.0 - MARGIN - bottom_margin;
                let turned = lay_out(&pieces, turned_width);
                if turned.1 > turned_width || turned.2 > turned_height {
                    return Err(PdfError::DoesNotFit {
                        sheet: sheet.token(),
                        width: upright.1,
                        height: upright.2,
                    });
                }
                (turned.0, turned.1, turned.2, (portrait.1, portrait.0))
            }
        }
        PageLayout::Tiled { .. } => {
            let tiled = lay_out(&pieces, usable_x * 4);
            (tiled.0, tiled.1, tiled.2, portrait)
        }
    };
    let scale_label = options.map_or("scale square: 100 mm on each side", |options| {
        options.scale_square
    });
    let picture = drawing(&placed, scale_label, contour);
    let construction_notice = match (
        folds.is_empty(),
        zippers.is_empty(),
        hooks_and_bars.is_empty(),
    ) {
        (false, false, false) => {
            Some("Dash-dot fold, do not cut. Zip filled to open. H hook, B bar.")
        }
        (false, true, false) => Some("Dash-dot fold, do not cut. H hook, B bar."),
        (true, false, false) => Some("Zip from filled to open square. H hook, B bar."),
        (true, true, false) => Some(HOOK_AND_BAR_NOTICE),
        (false, false, true) => Some(FOLD_AND_ZIPPER_NOTICE),
        (false, true, true) => Some(FOLD_NOTICE),
        (true, false, true) => Some(ZIPPER_NOTICE),
        (true, true, true) => None,
    };
    let construction_notices = [
        construction_notice,
        (!buttons.is_empty()).then_some(BUTTON_NOTICE),
    ];
    let contents = match layout {
        PageLayout::Single(_) => vec![sheet_content(
            &picture,
            (0, 0),
            size,
            None,
            notice,
            bottom_margin,
            construction_notices,
        )],
        PageLayout::Tiled { .. } => {
            if overlap < 0 || overlap >= usable_x || overlap >= usable_y {
                return Err(PdfError::BadOverlap { overlap });
            }
            let (step_x, step_y) = (usable_x - overlap, usable_y - overlap);
            let columns = 1 + (width - overlap - 1).max(0) / step_x;
            let rows = 1 + (height - overlap - 1).max(0) / step_y;
            let total = usize::try_from(rows * columns).unwrap_or(0);
            let mut out = Vec::with_capacity(total);
            for row in 0..rows {
                for column in 0..columns {
                    let number = usize::try_from(row * columns + column + 1).unwrap_or(0);
                    let at = (
                        usize::try_from(row + 1).unwrap_or(0),
                        usize::try_from(column + 1).unwrap_or(0),
                    );
                    out.push(sheet_content(
                        &picture,
                        (column * step_x, row * step_y),
                        size,
                        Some((number, total, at.0, at.1)),
                        notice,
                        bottom_margin,
                        construction_notices,
                    ));
                }
            }
            out
        }
    };
    let sheets = contents.len();
    Ok(PdfArtifact {
        bytes: assemble(&contents, size),
        record: record(
            pattern,
            layout,
            sheets,
            (width, height),
            size.0 > size.1,
            &pieces,
            construction,
        ),
        sheets,
    })
}
