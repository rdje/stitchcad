//! Factory Profile settings used by the HPGL draft writer.

use super::{
    concrete_value, field_decision, format_record, format_refusal, geometry_resolution,
    notch_count, optional_field, require_profile_pin, required_field, resolved_notch_geometry,
    scalar_candidate_fields, unresolved_record, DraftGeometry, DraftShrinkage, DxfFieldDecision,
};
use sc_artifacts::{
    write_hpgl_draft_with_notch_geometry, write_hpgl_review, Flattening, HpglArtifact,
    HpglBoundarySettings, HpglDraftNotice, HpglDraftSettings, HpglError, HpglPathSettings,
    HpglReviewSettings, MarkKind, NotchGeometry, Pattern, HPGL_TARGET,
};
use sc_constraints::{Limits, Origin, Outcome, Solution};
use sc_core::{
    command::{ArtifactDisposition, ArtifactImpact, ArtifactStage},
    ontology::SelectedProfilePin,
};
use sc_geometry::{Allowance, Corner, Offset, Outline};
use sc_profiles::{
    check_cutting_width, CandidateOutcome, GeometryRejection, Kind, ParamValue, Profile, Refusal,
    Resolve, State, SCHEMA_VERSION,
};
use sc_store::Value;
use std::collections::BTreeMap;
use std::num::NonZeroU8;

const PEN_FIELD: &str = "hpgl_pens";
const ALLOWANCE_FIELD: &str = "seam_allowance_policy";
const KNIFE_FIELD: &str = "min_knife_radius_mm";
const NOTCH_FIELD: &str = "notch_geometry";

pub(crate) fn write_profile_hpgl_draft(
    pin: &SelectedProfilePin,
    profile: &Profile,
    roll_width_um: i64,
    flattening: Flattening,
    redraw: impl FnMut(
        &Solution,
        &DraftShrinkage<'_>,
        PlotContour,
    ) -> Result<Pattern, GeometryRejection>,
) -> Result<HpglArtifact, Refusal> {
    require_profile_pin(pin, profile, HPGL_TARGET)?;
    let parameter = required_field(profile, PEN_FIELD, Kind::PenMap)?;
    let decision = field_decision(parameter, ArtifactStage::Draft, None);
    if decision.policy.disposition() == ArtifactDisposition::Block {
        return Err(format_refusal(
            &decision,
            "release_unknown_blocking",
            "ask a person to record the pen assignments",
        ));
    }
    let Some(ParamValue::Pens(assignments)) = parameter.value.as_ref() else {
        return Err(format_refusal(
            &decision,
            "profile_field_missing",
            "declare the pen assignments",
        ));
    };

    let allowance = PlotAllowance::bind(profile)?;
    let shrinkage = DraftShrinkage::bind(profile)?;
    let PreparedPlot {
        drawing,
        flattening,
        solution,
        contour,
        allowance_field,
        notches,
    } = check_candidate(profile, flattening, &shrinkage, allowance, redraw)?;
    let (pens, used_pens) = plot_pens(&drawing, assignments, contour.plots_cut())?;
    let mut fields = BTreeMap::from([(PEN_FIELD.to_owned(), format_record(&decision, used_pens))]);
    let mut notices = Vec::new();
    if decision.policy.preference_badge() {
        notices.push(HpglDraftNotice::PreferredPenMap);
    }
    let mut unresolved = Vec::new();
    let notch_geometry = match notches {
        DraftGeometry::Authored => NotchGeometry::Authored,
        DraftGeometry::Open(record) => {
            notices.push(HpglDraftNotice::OpenNotches);
            unresolved.push(record);
            NotchGeometry::Open
        }
        DraftGeometry::Resolved {
            policy,
            field,
            value,
        } => {
            if field.policy.disposition() == ArtifactDisposition::Badge {
                notices.push(HpglDraftNotice::AssumedNotchGeometry);
            }
            if field.policy.preference_badge() {
                notices.push(HpglDraftNotice::PreferredNotchGeometry);
            }
            fields.insert(NOTCH_FIELD.to_owned(), format_record(&field, value));
            policy
        }
    };
    if let PlotAllowance::Open(field, resolve) = allowance {
        notices.push(HpglDraftNotice::OpenCutContours);
        unresolved.push(unresolved_record(
            &field,
            resolve,
            "cut_boundary_and_notch_strokes_omitted",
            drawing
                .pieces
                .iter()
                .map(|piece| (piece, Some(notch_count(piece))))
                .collect(),
        ));
    }
    if contour == PlotContour::Net {
        notices.push(HpglDraftNotice::DownstreamAllowance);
    }
    if let Some((field, value)) = allowance_field {
        if field.policy.disposition() == ArtifactDisposition::Badge {
            notices.push(HpglDraftNotice::AssumedAllowance);
        }
        if field.policy.preference_badge() {
            notices.push(HpglDraftNotice::PreferredAllowance);
        }
        fields.insert(ALLOWANCE_FIELD.to_owned(), format_record(&field, value));
    }
    match shrinkage {
        DraftShrinkage::Undeclared => {}
        DraftShrinkage::Open(field, resolve) => {
            notices.push(HpglDraftNotice::UncompensatedShrinkage);
            unresolved.push(unresolved_record(
                &field,
                resolve,
                "shrinkage_compensation_omitted",
                drawing.pieces.iter().map(|piece| (piece, None)).collect(),
            ));
        }
        DraftShrinkage::Resolved(field, value, _) => {
            if field.policy.disposition() == ArtifactDisposition::Badge {
                notices.push(HpglDraftNotice::AssumedShrinkage);
            }
            if field.policy.preference_badge() {
                notices.push(HpglDraftNotice::PreferredShrinkage);
            }
            fields.insert(
                field.parameter.name.clone(),
                format_record(&field, value.to_value()),
            );
        }
    }
    let candidate_fields =
        scalar_candidate_fields(profile, &solution, |name| fields.contains_key(name));
    let mut origins = solution
        .selections
        .iter()
        .filter(|selection| candidate_fields.contains_key(&selection.name))
        .map(|selection| &selection.origin);
    if origins.clone().any(|origin| *origin == Origin::Assumed) {
        notices.push(HpglDraftNotice::AssumedProfileValues);
    }
    if origins.any(|origin| {
        matches!(
            origin,
            Origin::PreferenceHeld | Origin::PreferenceOverridden(_)
        )
    }) {
        notices.push(HpglDraftNotice::ProfilePreferences);
    }
    let refused = |field: &str, message: String| Refusal {
        code: "hpgl_draft_refused",
        field: field.to_owned(),
        message,
    };
    let mut artifact = pens
        .write(
            &drawing,
            flattening,
            roll_width_um,
            decision.policy.disposition() == ArtifactDisposition::Badge,
            &notices,
            notch_geometry,
        )
        .map_err(|error| {
            let field = if matches!(
                notch_geometry,
                NotchGeometry::Slit { .. } | NotchGeometry::V { .. }
            ) && matches!(
                error,
                HpglError::InvalidNotch { .. } | HpglError::InvalidStroke { role: "notch", .. }
            ) {
                "parameters[notch_geometry]"
            } else {
                "drawing"
            };
            refused(field, error.to_string())
        })?;
    let Value::Object(mut record) =
        sc_store::parse(&artifact.record).map_err(|error| refused("record", error.to_string()))?
    else {
        return Err(refused(
            "record",
            "the HPGL record must be an object".to_owned(),
        ));
    };
    record.insert(
        "factory_candidate_fields".to_owned(),
        Value::Object(candidate_fields),
    );
    record.insert(
        "factory_format".to_owned(),
        Value::Object(BTreeMap::from([
            (
                "profile_id".to_owned(),
                Value::Text(profile.profile_id.clone()),
            ),
            (
                "schema_version".to_owned(),
                Value::Text(SCHEMA_VERSION.to_owned()),
            ),
            (
                "content_version".to_owned(),
                Value::Text(profile.content_version.to_string()),
            ),
            ("fields".to_owned(), Value::Object(fields)),
        ])),
    );
    if !unresolved.is_empty() {
        record.insert(
            "factory_unresolved_fields".to_owned(),
            Value::List(unresolved),
        );
    }
    if !matches!(allowance, PlotAllowance::Undeclared) {
        let mode = match contour {
            PlotContour::Omitted => "open",
            PlotContour::WithAllowance => "included_in_contour",
            PlotContour::Net => "generated_downstream",
        };
        record.insert("seam_allowance".to_owned(), Value::Text(mode.to_owned()));
    }
    if let (PlotContour::Net, Some(Value::List(losses))) = (contour, record.get_mut("losses")) {
        losses.push(Value::Text(
            "cut_boundary_and_cut_notch_strokes_omitted_for_downstream_allowance".to_owned(),
        ));
    }
    artifact.record = Value::Object(record).to_text();
    Ok(artifact)
}

#[derive(Clone, Copy)]
enum PlotAllowance<'a> {
    Undeclared,
    Open(DxfFieldDecision<'a>, Resolve),
    Declared(DxfFieldDecision<'a>),
}

impl<'a> PlotAllowance<'a> {
    fn bind(profile: &'a Profile) -> Result<Self, Refusal> {
        let Some(parameter) = optional_field(profile, ALLOWANCE_FIELD, Kind::Enum)? else {
            return Ok(Self::Undeclared);
        };
        let field = field_decision(
            parameter,
            ArtifactStage::Draft,
            Some(ArtifactImpact::Allowance),
        );
        if parameter.state == State::Unknown {
            let resolve = geometry_resolution(&field, "seam allowance policy")?;
            Ok(Self::Open(field, resolve))
        } else {
            Ok(Self::Declared(field))
        }
    }

    fn select(
        self,
        solution: &Solution,
    ) -> Result<(PlotContour, Option<(DxfFieldDecision<'a>, Value)>), Refusal> {
        match self {
            Self::Undeclared => Ok((PlotContour::WithAllowance, None)),
            Self::Open(..) => Ok((PlotContour::Omitted, None)),
            Self::Declared(mut field) => {
                let value = concrete_value(&mut field, Some(solution))?;
                let contour = match value.as_text() {
                    Some("included") => PlotContour::WithAllowance,
                    Some("excluded") => PlotContour::Net,
                    _ => {
                        return Err(format_refusal(
                            &field,
                            "profile_type_mismatch",
                            "choose included or excluded allowance",
                        ))
                    }
                };
                Ok((contour, Some((field, value))))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlotContour {
    Omitted,
    WithAllowance,
    Net,
}

impl PlotContour {
    fn plots_cut(self) -> bool {
        self != Self::Omitted
    }

    pub(crate) fn check_bends(
        self,
        solution: &Solution,
        shrinkage: &DraftShrinkage<'_>,
        piece: &str,
        net: &Outline,
        offset: &Offset,
    ) -> Result<(), GeometryRejection> {
        match self {
            Self::Omitted => Ok(()),
            Self::WithAllowance => shrinkage.check_cut_bends(solution, piece, offset),
            Self::Net => {
                if !solution
                    .selections
                    .iter()
                    .any(|field| field.name == KNIFE_FIELD)
                {
                    return Ok(());
                }
                let zero = Allowance {
                    width: 0,
                    corner: Corner::Miter,
                };
                let contour = net
                    .offset(&vec![zero; net.curves().len()], crate::draft::TOLERANCE)
                    .map_err(|error| GeometryRejection {
                        fields: vec![KNIFE_FIELD.to_owned(), ALLOWANCE_FIELD.to_owned()],
                        message: format!("{piece} has no retained net bends: {error}"),
                    })?;
                shrinkage.check_cut_bends(solution, piece, &contour)
            }
        }
    }
}

fn select_notches<'a>(
    profile: &'a Profile,
    drawing: &mut Pattern,
) -> Result<DraftGeometry<'a, NotchGeometry>, Refusal> {
    let affected: Vec<_> = drawing
        .pieces
        .iter()
        .filter_map(|piece| {
            let count = notch_count(piece);
            (count > 0).then_some((piece, Some(count)))
        })
        .collect();
    if affected.is_empty() {
        return Ok(DraftGeometry::Authored);
    }
    let Some(parameter) = optional_field(profile, NOTCH_FIELD, Kind::NotchSpec)? else {
        return Ok(DraftGeometry::Authored);
    };
    let field = field_decision(parameter, ArtifactStage::Draft, Some(ArtifactImpact::Notch));
    match parameter.state {
        State::Unknown => {
            let resolve = geometry_resolution(&field, "notch geometry")?;
            let record = unresolved_record(&field, resolve, "notch_strokes_omitted", affected);
            for piece in &mut drawing.pieces {
                piece.marks.retain(|mark| mark.kind == MarkKind::Drill);
            }
            Ok(DraftGeometry::Open(record))
        }
        State::Choice => Err(format_refusal(
            &field,
            "profile_choice_unresolved",
            "select a concrete notch geometry before writing it",
        )),
        _ => {
            let (policy, value) = resolved_notch_geometry(&field, "plotter draft")?;
            Ok(DraftGeometry::Resolved {
                policy,
                field,
                value: value.to_value(),
            })
        }
    }
}

struct PlotPens {
    draw: NonZeroU8,
    cut: Option<NonZeroU8>,
    notch: Option<NonZeroU8>,
    drill: Option<NonZeroU8>,
}

impl PlotPens {
    fn write(
        self,
        drawing: &Pattern,
        flattening: Flattening,
        roll_width_um: i64,
        assumed_pens: bool,
        notices: &[HpglDraftNotice],
        notch_geometry: NotchGeometry,
    ) -> Result<HpglArtifact, sc_artifacts::HpglError> {
        if let Some(cut) = self.cut {
            let settings = HpglDraftSettings {
                paths: HpglPathSettings {
                    boundaries: HpglBoundarySettings {
                        roll_width_um,
                        cut,
                        draw: self.draw,
                    },
                    notch: self.notch,
                    drill: self.drill,
                },
                assumed_pens,
            };
            write_hpgl_draft_with_notch_geometry(
                drawing,
                flattening,
                settings,
                notices,
                notch_geometry,
            )
        } else {
            let settings = HpglReviewSettings {
                roll_width_um,
                draw: self.draw,
                drill: self.drill,
                assumed_pens,
            };
            write_hpgl_review(drawing, flattening, settings, notices)
        }
    }
}

fn plot_pens(
    drawing: &Pattern,
    assignments: &BTreeMap<String, i64>,
    plot_cut: bool,
) -> Result<(PlotPens, Value), Refusal> {
    let mut used = BTreeMap::new();
    let mut pen = |role: &str| {
        let value = assignments
            .get(role)
            .and_then(|value| u8::try_from(*value).ok())
            .and_then(NonZeroU8::new)
            .ok_or_else(|| Refusal {
                code: "hpgl_pen_assignment",
                field: format!("parameters[{PEN_FIELD}].value.{role}"),
                message: format!("assign a pen from 1 through 255 for {role}"),
            })?;
        used.insert(role.to_owned(), Value::Int(i64::from(value.get())));
        Ok(value)
    };
    let cut = plot_cut.then(|| pen("cut")).transpose()?;
    let draw = pen("draw")?;
    let marks = || drawing.pieces.iter().flat_map(|piece| &piece.marks);
    let has_notch = plot_cut && drawing.pieces.iter().any(|piece| notch_count(piece) > 0);
    let has_drill = marks().any(|mark| mark.kind == MarkKind::Drill);
    let notch = has_notch.then(|| pen("notch")).transpose()?;
    let drill = has_drill.then(|| pen("drill")).transpose()?;
    Ok((
        PlotPens {
            cut,
            draw,
            notch,
            drill,
        },
        Value::Object(used),
    ))
}

struct PreparedPlot<'a> {
    drawing: Pattern,
    flattening: Flattening,
    solution: Solution,
    contour: PlotContour,
    allowance_field: Option<(DxfFieldDecision<'a>, Value)>,
    notches: DraftGeometry<'a, NotchGeometry>,
}

fn check_candidate<'a>(
    profile: &'a Profile,
    flattening: Flattening,
    shrinkage: &DraftShrinkage<'_>,
    allowance: PlotAllowance<'a>,
    mut redraw: impl FnMut(
        &Solution,
        &DraftShrinkage<'_>,
        PlotContour,
    ) -> Result<Pattern, GeometryRejection>,
) -> Result<PreparedPlot<'a>, Refusal> {
    let refuse = |code, field: String, message: String| Refusal {
        code,
        field,
        message,
    };
    let search_failure = |message| {
        refuse(
            "hpgl_profile_constraints",
            "constraints_ast".to_owned(),
            message,
        )
    };
    let plot_cut = !matches!(allowance, PlotAllowance::Open(..));
    let mut roots: Vec<_> = ["max_cutting_width_mm", KNIFE_FIELD]
        .into_iter()
        .filter(|field| {
            plot_cut
                && profile
                    .parameters
                    .iter()
                    .any(|parameter| parameter.name == *field)
        })
        .collect();
    if matches!(allowance, PlotAllowance::Declared(_)) {
        roots.push(ALLOWANCE_FIELD);
    }
    let mut checked = None;
    let mut candidate_failure = None;
    let outcome = profile
        .check_artifact_candidates(HPGL_TARGET, &roots, Limits::default(), 16, |solution| {
            candidate_failure = None;
            let mut reject = |error: Refusal| {
                let rejection = GeometryRejection {
                    fields: vec![error.field.clone()],
                    message: error.message.clone(),
                };
                candidate_failure = Some(error);
                rejection
            };
            let (contour, allowance_field) = allowance.select(solution).map_err(&mut reject)?;
            let mut drawing = redraw(solution, shrinkage, contour)?;
            if contour == PlotContour::Net {
                for piece in &mut drawing.pieces {
                    piece.cut.clone_from(&piece.sew);
                    piece.marks.retain(|mark| mark.kind == MarkKind::Drill);
                }
            }
            let notches = if contour == PlotContour::WithAllowance {
                select_notches(profile, &mut drawing).map_err(&mut reject)?
            } else {
                DraftGeometry::Authored
            };
            let (drawing, flattening) = match *shrinkage {
                DraftShrinkage::Resolved(_, _, scale) if !scale.is_identity() => scale
                    .drawing(&drawing, flattening, plot_cut)
                    .map_err(reject)?,
                _ => (drawing, flattening),
            };
            if plot_cut {
                check_cutting_width(solution, &drawing)?;
            }
            checked = Some(PreparedPlot {
                drawing,
                flattening,
                solution: solution.clone(),
                contour,
                allowance_field,
                notches,
            });
            Ok(())
        })
        .map_err(|error| search_failure(error.to_string()))?;
    match outcome {
        CandidateOutcome::Accepted { .. } => checked
            .ok_or_else(|| search_failure("the checked candidate produced no drawing".to_owned())),
        CandidateOutcome::Discrete(resolution) => {
            if let Outcome::Satisfied(solution) = &resolution.outcome {
                let open = solution
                    .open_facts
                    .first()
                    .map(|fact| &fact.field)
                    .or_else(|| resolution.unresolved_unbounded_fields.first());
                if let Some(open) = open {
                    return Err(refuse(
                        "release_unknown_blocking",
                        open.clone(),
                        "ask a person to record the value for this plotter draft".to_owned(),
                    ));
                }
            }
            Err(search_failure(resolution.explanations.join("\n")))
        }
        CandidateOutcome::Stopped {
            rejected, reason, ..
        } => {
            if let Some(error) = candidate_failure {
                return Err(error);
            }
            let mut messages = vec![format!("plotter candidate search stopped ({reason:?})")];
            messages.extend(rejected.iter().map(|rejection| {
                if rejection.fields.is_empty() {
                    rejection.message.clone()
                } else {
                    format!("{}: {}", rejection.fields.join(", "), rejection.message)
                }
            }));
            Err(search_failure(messages.join("\n")))
        }
    }
}
