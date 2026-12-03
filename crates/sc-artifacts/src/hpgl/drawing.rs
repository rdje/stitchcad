//! Placement and pen assignment for plotter drawings.

use super::labels::{Labels, PlotLabel, LABEL_SETUP};
use super::{
    append_closed_path, bounds, frame_record, pair, project_outline, project_point, quantize,
    start_plot, HpglArtifact, HpglDraftNotice, HpglError, MAX_PLOTTER_COORDINATE, PLOTTER_UNIT_UM,
};
use crate::canonical::from_lowest;
use crate::notch::{notch_strokes, profile_notch_strokes};
use crate::{DrawnPiece, Flattening, Line, MarkKind, NotchGeometry, Pattern};
use sc_core::ontology::NotchProfileBindings;
use sc_geometry::Point;
use sc_store::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::num::NonZeroU8;

const PIECE_GAP: i64 = 5_000 / PLOTTER_UNIT_UM;
const DRILL_ARM_UM: i64 = 1_000;

/// Roll width and pens for the two boundary roles in a plotter draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HpglBoundarySettings {
    /// Available roll width, in whole micrometres.
    pub roll_width_um: i64,
    /// The pen carrying the cut boundaries.
    pub cut: NonZeroU8,
    /// The pen carrying the sew boundaries.
    pub draw: NonZeroU8,
}

/// Pens and roll settings for boundary and annotation paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HpglPathSettings {
    /// Settings for the underlying cut and draw paths.
    pub boundaries: HpglBoundarySettings,
    /// Pen needed only when there are notch strokes.
    pub notch: Option<NonZeroU8>,
    /// Pen needed only when there are drill symbols.
    pub drill: Option<NonZeroU8>,
}

/// Path settings and the pen-map qualification to show on a plotter draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HpglDraftSettings {
    /// Settings for the written geometry and assigned pens.
    pub paths: HpglPathSettings,
    /// Whether the pen assignments rest on an assumption.
    pub assumed_pens: bool,
}

/// Settings for a plotted review of the sew lines without cut contours or notches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HpglReviewSettings {
    /// Available roll width, in whole micrometres.
    pub roll_width_um: i64,
    /// The pen carrying the sew lines, grain, internal lines and labels.
    pub draw: NonZeroU8,
    /// Pen needed only when there are drill symbols.
    pub drill: Option<NonZeroU8>,
    /// Whether the pen assignments rest on an assumption.
    pub assumed_pens: bool,
}

struct MarkPens<'a> {
    notch: Option<NonZeroU8>,
    drill: Option<NonZeroU8>,
    notch_geometry: NotchGeometry,
    logical_notches: Option<&'a BTreeMap<NotchProfileBindings, NotchGeometry>>,
}

impl From<HpglPathSettings> for MarkPens<'_> {
    fn from(paths: HpglPathSettings) -> Self {
        Self {
            notch: paths.notch,
            drill: paths.drill,
            notch_geometry: NotchGeometry::Authored,
            logical_notches: None,
        }
    }
}

type PlotLine = [[i64; 2]; 2];

#[derive(Default)]
struct AnnotationPaths {
    draw: Vec<Line>,
    notches: Vec<[Option<Line>; 2]>,
    drill: Vec<Line>,
    draws_logical_notches: bool,
}

struct ProjectedAnnotations {
    draw: Vec<PlotLine>,
    notch: Vec<PlotLine>,
    drill: Vec<PlotLine>,
}

impl AnnotationPaths {
    fn for_piece(
        piece: &DrawnPiece,
        cut_notches: Option<&MarkPens<'_>>,
    ) -> Result<Self, HpglError> {
        let mut paths = Self {
            draw: piece.internal.clone(),
            ..Self::default()
        };
        paths.draw.push(piece.grain);
        paths.draw.sort_unstable();
        let mut marks = piece.marks.clone();
        marks.sort_unstable();
        for mark in marks {
            match mark.kind {
                MarkKind::SlitNotch | MarkKind::VNotch | MarkKind::ProfileNotch(_) => {
                    let Some(settings) = cut_notches else {
                        continue;
                    };
                    let strokes = match mark.kind {
                        MarkKind::ProfileNotch(bindings) => {
                            profile_notch_strokes(&mark, bindings, settings.logical_notches)
                        }
                        _ => notch_strokes(&mark, settings.notch_geometry),
                    }
                    .map_err(|reason| HpglError::InvalidNotch {
                        piece: piece.name.clone(),
                        reason,
                    })?;
                    if strokes.iter().any(Option::is_some) {
                        paths.draws_logical_notches |=
                            matches!(mark.kind, MarkKind::ProfileNotch(_));
                        paths.notches.push(strokes);
                    }
                }
                MarkKind::Drill => {
                    let [x, y] = [mark.at.x(), mark.at.y()];
                    let point =
                        |dx, dy| Point::new(x + dx, y + dy).map_err(|_| HpglError::CoordinateRange);
                    paths.drill.extend([
                        Line {
                            from: point(-DRILL_ARM_UM, 0)?,
                            to: point(DRILL_ARM_UM, 0)?,
                        },
                        Line {
                            from: point(0, -DRILL_ARM_UM)?,
                            to: point(0, DRILL_ARM_UM)?,
                        },
                    ]);
                }
            }
        }
        Ok(paths)
    }

    fn vertices(&self) -> impl Iterator<Item = &Point> {
        self.draw
            .iter()
            .chain(self.notches.iter().flatten().flatten())
            .chain(&self.drill)
            .flat_map(|line| [&line.from, &line.to])
    }

    fn project(
        &self,
        piece: &DrawnPiece,
        origin: [i64; 2],
        placement: [i64; 2],
        achieved: &mut i64,
    ) -> Result<ProjectedAnnotations, HpglError> {
        let mut project_line = |role, line: &Line| {
            let (from, first_error) = project_point(line.from, origin, placement)?;
            let (to, last_error) = project_point(line.to, origin, placement)?;
            if from == to {
                return Err(HpglError::InvalidStroke {
                    piece: piece.name.clone(),
                    role,
                });
            }
            *achieved = (*achieved).max(first_error).max(last_error);
            Ok([from, to])
        };
        let draw = self
            .draw
            .iter()
            .map(|line| project_line("draw", line))
            .collect::<Result<_, _>>()?;
        let mut notch = Vec::new();
        for strokes in &self.notches {
            let [first, second] = strokes;
            let first = first
                .as_ref()
                .map(|line| project_line("notch", line))
                .transpose()?;
            let second = second
                .as_ref()
                .map(|line| project_line("notch", line))
                .transpose()?;
            if matches!((first, second), (Some([left, _]), Some([right, _])) if left == right) {
                return Err(HpglError::InvalidNotch {
                    piece: piece.name.clone(),
                    reason: "The V mouth collapses at plotter resolution.",
                });
            }
            notch.extend([first, second].into_iter().flatten());
        }
        let drill = self
            .drill
            .iter()
            .map(|line| project_line("drill", line))
            .collect::<Result<_, _>>()?;
        Ok(ProjectedAnnotations { draw, notch, drill })
    }
}

struct PlacedPiece {
    cut: Vec<[i64; 2]>,
    sew: Vec<[i64; 2]>,
    annotations: ProjectedAnnotations,
    labels: Vec<PlotLabel>,
}

fn append_lines(out: &mut String, lines: &[PlotLine]) {
    for [[x1, y1], [x2, y2]] in lines {
        let _ = write!(out, "PU{x1},{y1};PD{x2},{y2};PU;");
    }
}

fn select_pen(out: &mut String, current: &mut NonZeroU8, next: NonZeroU8) {
    if *current != next {
        let _ = write!(out, "SP{next};");
        *current = next;
    }
}

fn project_boundary(
    piece: &DrawnPiece,
    role: &'static str,
    points: &[Point],
    origin: [i64; 2],
    placement: [i64; 2],
) -> Result<(Vec<[i64; 2]>, i64), HpglError> {
    project_outline(&from_lowest(points), origin, placement).map_err(|error| {
        if error == HpglError::InvalidOutline {
            HpglError::InvalidBoundary {
                piece: piece.name.clone(),
                boundary: role,
            }
        } else {
            error
        }
    })
}

/// Lay out the cut and sew boundaries of a single-size drawing on a plotter roll.
///
/// Pieces are placed in name order, without rotation or scaling, with a 5 mm gap between
/// their bounding rectangles. Sew boundaries are plotted before cut boundaries.
///
/// # Errors
/// Refuses an invalid drawing, invalid boundary, unsupported flattening or a piece
/// that does not fit the roll at full scale.
pub fn write_hpgl_boundaries(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglBoundarySettings,
) -> Result<HpglArtifact, HpglError> {
    write_pattern_paths(
        pattern,
        flattening,
        settings.roll_width_um,
        settings.draw,
        Some(settings.cut),
        None,
        LabelMode::Omit,
    )
}

/// Lay out the boundaries and the drawing's grain, internal lines, notches and drill marks.
///
/// Notches follow their authored strokes. A drill is shown as a centred two-millimetre
/// cross. The prepared drawing is for review and its labels are omitted.
///
/// # Errors
/// Refuses the same invalid geometry as [`write_hpgl_boundaries`], a missing pen for an
/// emitted mark or a stroke that cannot be plotted at the available resolution.
pub fn write_hpgl_paths(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglPathSettings,
) -> Result<HpglArtifact, HpglError> {
    write_pattern_paths(
        pattern,
        flattening,
        settings.boundaries.roll_width_um,
        settings.boundaries.draw,
        Some(settings.boundaries.cut),
        Some(settings.into()),
        LabelMode::Omit,
    )
}

/// Write a review draft with the placed drawing paths, piece labels and visible qualifications.
///
/// The draw pen writes each piece's name, size, cut quantity and unapproved status. It also
/// writes authored labels at their placed anchors. Printable ASCII labels are terminated
/// by the standard HPGL end-of-text character.
///
/// # Errors
/// Refuses any invalidity of [`write_hpgl_paths`], a label outside printable ASCII or a
/// complete labelled piece that does not fit the requested roll width.
pub fn write_hpgl_draft(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglDraftSettings,
) -> Result<HpglArtifact, HpglError> {
    write_hpgl_draft_with_notices(pattern, flattening, settings, &[])
}

/// Writes a plotter draft with the given qualifications on each piece and in the record.
///
/// # Errors
/// Refuses any invalidity of [`write_hpgl_draft`] or a piece that cannot fit with its notices.
pub fn write_hpgl_draft_with_notices(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglDraftSettings,
    notices: &[HpglDraftNotice],
) -> Result<HpglArtifact, HpglError> {
    write_hpgl_draft_with_notch_geometry(
        pattern,
        flattening,
        settings,
        notices,
        NotchGeometry::Authored,
    )
}

/// Writes a plotter draft using the given physical notch geometry and qualifications.
///
/// # Errors
/// Refuses any invalidity of [`write_hpgl_draft_with_notices`] or unrepresentable notch geometry.
pub fn write_hpgl_draft_with_notch_geometry(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglDraftSettings,
    notices: &[HpglDraftNotice],
    notch_geometry: NotchGeometry,
) -> Result<HpglArtifact, HpglError> {
    write_hpgl_draft_paths(
        pattern,
        flattening,
        settings,
        notices,
        notch_geometry,
        None,
        None,
    )
}

/// Writes a plotter draft with prepared settings for each emitted logical notch.
///
/// # Errors
/// Refuses missing settings, collapsed strokes or mouths, or an invalid plotter draft.
pub fn write_hpgl_draft_with_logical_notches(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglDraftSettings,
    notices: &[HpglDraftNotice],
    notch_geometry: NotchGeometry,
    logical_notches: &BTreeMap<NotchProfileBindings, NotchGeometry>,
) -> Result<HpglArtifact, HpglError> {
    write_hpgl_draft_paths(
        pattern,
        flattening,
        settings,
        notices,
        notch_geometry,
        Some(logical_notches),
        None,
    )
}

/// Writes a plotter draft with the checked cut instructions in each piece's header.
///
/// # Errors
/// Refuses invalid geometry, out-of-range labels or pieces that do not fit with their headers.
pub fn write_hpgl_draft_with_cut_labels(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglDraftSettings,
    notices: &[HpglDraftNotice],
    notch_geometry: NotchGeometry,
    logical_notches: Option<&BTreeMap<NotchProfileBindings, NotchGeometry>>,
    cut_labels: &BTreeMap<String, String>,
) -> Result<HpglArtifact, HpglError> {
    write_hpgl_draft_paths(
        pattern,
        flattening,
        settings,
        notices,
        notch_geometry,
        logical_notches,
        Some(cut_labels),
    )
}

fn write_hpgl_draft_paths(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglDraftSettings,
    notices: &[HpglDraftNotice],
    notch_geometry: NotchGeometry,
    logical_notches: Option<&BTreeMap<NotchProfileBindings, NotchGeometry>>,
    cut_labels: Option<&BTreeMap<String, String>>,
) -> Result<HpglArtifact, HpglError> {
    write_pattern_paths(
        pattern,
        flattening,
        settings.paths.boundaries.roll_width_um,
        settings.paths.boundaries.draw,
        Some(settings.paths.boundaries.cut),
        Some(MarkPens {
            notch_geometry,
            logical_notches,
            ..settings.paths.into()
        }),
        LabelMode::Draft {
            assumed_pens: settings.assumed_pens,
            notices,
            cut_labels,
        },
    )
}

/// Plots sew lines, independent marks and labels without cut contours or cut-anchored notches.
///
/// # Errors
/// Refuses invalid plotted paths, missing used pens, invalid labels or overwide placement.
pub fn write_hpgl_review(
    pattern: &Pattern,
    flattening: Flattening,
    settings: HpglReviewSettings,
    notices: &[HpglDraftNotice],
) -> Result<HpglArtifact, HpglError> {
    write_pattern_paths(
        pattern,
        flattening,
        settings.roll_width_um,
        settings.draw,
        None,
        Some(MarkPens {
            notch: None,
            drill: settings.drill,
            notch_geometry: NotchGeometry::Open,
            logical_notches: None,
        }),
        LabelMode::Draft {
            assumed_pens: settings.assumed_pens,
            notices,
            cut_labels: None,
        },
    )
}

#[derive(Clone, Copy)]
enum LabelMode<'a> {
    Omit,
    Draft {
        assumed_pens: bool,
        notices: &'a [HpglDraftNotice],
        cut_labels: Option<&'a BTreeMap<String, String>>,
    },
}

fn write_pattern_paths(
    pattern: &Pattern,
    flattening: Flattening,
    roll_width_um: i64,
    draw_pen: NonZeroU8,
    cut_pen: Option<NonZeroU8>,
    annotations: Option<MarkPens<'_>>,
    label_mode: LabelMode<'_>,
) -> Result<HpglArtifact, HpglError> {
    if flattening.achieved < 0 || flattening.achieved > flattening.bound {
        return Err(HpglError::TessellationBound);
    }
    let roll_width = roll_width_um / PLOTTER_UNIT_UM;
    if !(1..=MAX_PLOTTER_COORDINATE).contains(&roll_width) {
        return Err(HpglError::InvalidRollWidth);
    }
    let size = &pattern
        .pieces
        .first()
        .ok_or(HpglError::InvalidDrawing)?
        .size;
    let mut pieces: Vec<_> = pattern.pieces.iter().collect();
    pieces.sort_by(|left, right| left.name.cmp(&right.name));
    if size.is_empty()
        || pieces
            .iter()
            .any(|piece| &piece.size != size || piece.name.is_empty())
    {
        return Err(HpglError::InvalidDrawing);
    }
    for window in pieces.windows(2) {
        if let [left, right] = window {
            if left.name == right.name {
                return Err(HpglError::DuplicatePiece(left.name.clone()));
            }
        }
    }

    let mut plots = Vec::with_capacity(pieces.len());
    let mut placement_records = Vec::with_capacity(pieces.len());
    let (mut x, mut y, mut row_height) = (0, 0, 0);
    let (mut frame_width, mut frame_height, mut achieved) = (0, 0, 0);
    let notch_geometry = annotations
        .as_ref()
        .map_or(NotchGeometry::Open, |pens| pens.notch_geometry);
    let mut draws_logical_notches = false;
    for piece in pieces {
        let paths = if annotations.is_some() {
            AnnotationPaths::for_piece(piece, cut_pen.and(annotations.as_ref()))?
        } else {
            AnnotationPaths::default()
        };
        draws_logical_notches |= paths.draws_logical_notches;
        let cut_points = cut_pen.map_or(&[][..], |_| piece.cut.as_slice());
        let (mut origin, mut high) =
            bounds(cut_points.iter().chain(&piece.sew).chain(paths.vertices()))?;
        let labels = if let LabelMode::Draft {
            assumed_pens,
            notices,
            cut_labels,
        } = label_mode
        {
            let [left, _] = origin;
            let [_, top] = high;
            let checked = cut_labels.and_then(|labels| labels.get(&piece.name).map(String::as_str));
            let labels = Labels::for_piece(piece, [left, top], assumed_pens, notices, checked)?;
            (origin, high) = labels.include_in_bounds(origin, high)?;
            Some(labels)
        } else {
            None
        };
        let [high_x, high_y] = high;
        let [low_x, low_y] = origin;
        let width_um = high_x - low_x;
        if width_um > roll_width_um {
            return Err(HpglError::PieceTooWide(piece.name.clone()));
        }
        let width = quantize(width_um)?;
        let height = quantize(high_y - low_y)?;
        if width > roll_width {
            return Err(HpglError::PieceTooWide(piece.name.clone()));
        }
        if x + width > roll_width {
            x = 0;
            y += row_height + PIECE_GAP;
            row_height = 0;
        }
        let placement = [x, y];
        let cut = if cut_pen.is_some() {
            let (cut, error) = project_boundary(piece, "cut", cut_points, origin, placement)?;
            achieved = achieved.max(error);
            cut
        } else {
            Vec::new()
        };
        let (sew, sew_error) = project_boundary(piece, "sew", &piece.sew, origin, placement)?;
        achieved = achieved.max(sew_error);
        let annotations = paths.project(piece, origin, placement, &mut achieved)?;
        let labels = labels
            .map(|labels| labels.project(origin, placement, &mut achieved))
            .transpose()?
            .unwrap_or_default();
        frame_width = frame_width.max(x + width);
        frame_height = frame_height.max(y + height);
        row_height = row_height.max(height);
        x += width + PIECE_GAP;
        plots.push(PlacedPiece {
            cut,
            sew,
            annotations,
            labels,
        });
        placement_records.push(Value::Object(BTreeMap::from([
            ("piece".to_owned(), Value::Text(piece.name.clone())),
            ("source_origin_um".to_owned(), pair(origin)),
            ("placement_plotter_units".to_owned(), pair(placement)),
        ])));
    }

    let frame = [frame_width, frame_height];
    let mut text = start_plot(frame, draw_pen);
    if matches!(label_mode, LabelMode::Draft { .. }) {
        text.push_str(LABEL_SETUP);
    }
    for piece in &plots {
        append_closed_path(&mut text, &piece.sew)?;
        append_lines(&mut text, &piece.annotations.draw);
        for label in &piece.labels {
            label.append_to(&mut text);
        }
    }
    let mut current = draw_pen;
    let mut pens = BTreeMap::from([("draw".to_owned(), Value::Int(i64::from(draw_pen.get())))]);
    let mut mark_encodings = BTreeMap::new();
    if let Some(annotations) = &annotations {
        let notch_encoding = if draws_logical_notches {
            "bound_profile_strokes"
        } else {
            match notch_geometry {
                NotchGeometry::Slit { .. } => "profile_slit",
                NotchGeometry::V { .. } => "profile_v",
                NotchGeometry::Authored | NotchGeometry::Open => "authored_strokes",
            }
        };
        for (role, pen, encoding) in [
            ("notch", annotations.notch, notch_encoding),
            ("drill", annotations.drill, "crosses"),
        ] {
            let lines: fn(&PlacedPiece) -> &[PlotLine] = if role == "notch" {
                |piece| &piece.annotations.notch
            } else {
                |piece| &piece.annotations.drill
            };
            if plots.iter().any(|piece| !lines(piece).is_empty()) {
                let pen = pen.ok_or(HpglError::MissingPen(role))?;
                select_pen(&mut text, &mut current, pen);
                for piece in &plots {
                    append_lines(&mut text, lines(piece));
                }
                pens.insert(role.to_owned(), Value::Int(i64::from(pen.get())));
                mark_encodings.insert(role.to_owned(), Value::Text(encoding.to_owned()));
            }
        }
    }
    if let Some(cut_pen) = cut_pen {
        select_pen(&mut text, &mut current, cut_pen);
        for piece in &plots {
            append_closed_path(&mut text, &piece.cut)?;
        }
        pens.insert("cut".to_owned(), Value::Int(i64::from(cut_pen.get())));
    }
    text.push_str("SP0;\n");

    let mut record = frame_record(frame, achieved);
    record.extend([
        ("design".to_owned(), Value::Text(pattern.design.clone())),
        (
            "design_revision".to_owned(),
            Value::Text(pattern.revision.clone()),
        ),
        ("size".to_owned(), Value::Text(size.clone())),
        ("roll_width_um".to_owned(), Value::Int(roll_width_um)),
        (
            "piece_gap_um".to_owned(),
            Value::Int(PIECE_GAP * PLOTTER_UNIT_UM),
        ),
        ("placements".to_owned(), Value::List(placement_records)),
        (
            "tessellation_bound_um".to_owned(),
            Value::Int(flattening.bound),
        ),
        (
            "tessellation_achieved_um".to_owned(),
            Value::Int(flattening.achieved),
        ),
        ("pens".to_owned(), Value::Object(pens)),
    ]);
    let mut losses = match label_mode {
        LabelMode::Draft {
            assumed_pens,
            notices,
            cut_labels,
        } => {
            record.insert("assumed_pens".to_owned(), Value::Bool(assumed_pens));
            if let Some(labels) = cut_labels {
                let emitted = pattern
                    .pieces
                    .iter()
                    .filter_map(|piece| {
                        labels
                            .get(&piece.name)
                            .map(|label| (piece.name.clone(), Value::Text(label.clone())))
                    })
                    .collect::<BTreeMap<_, _>>();
                if !emitted.is_empty() {
                    record.insert("cut_labels".to_owned(), Value::Object(emitted));
                }
            }
            if !notices.is_empty() {
                record.insert(
                    "draft_notices".to_owned(),
                    Value::List(
                        notices
                            .iter()
                            .map(|notice| Value::Text(notice.label().to_owned()))
                            .collect(),
                    ),
                );
            }
            if mark_encodings.is_empty() {
                Vec::new()
            } else {
                vec![Value::Text("device_tool_commands_omitted".to_owned())]
            }
        }
        LabelMode::Omit if annotations.is_some() => vec![Value::Text("labels_omitted".to_owned())],
        LabelMode::Omit => vec![Value::Text("boundaries_only".to_owned())],
    };
    if cut_pen.is_none() {
        losses.push(Value::Text("cut_boundaries_and_notches_omitted".to_owned()));
    }
    record.insert("losses".to_owned(), Value::List(losses));
    if !mark_encodings.is_empty() {
        record.insert("mark_encodings".to_owned(), Value::Object(mark_encodings));
    }
    Ok(HpglArtifact {
        text,
        record: Value::Object(record).to_text(),
    })
}
