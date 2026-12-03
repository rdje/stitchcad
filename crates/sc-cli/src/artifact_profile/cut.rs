use super::composition::NOTCH_FIELD;
use super::{
    concrete_value, field_decision, format_refusal, geometry_resolution, optional_field,
    resolved_notch_geometry, unresolved_record, DraftGeometry, DraftShrinkage, DxfFieldDecision,
};
use sc_artifacts::{MarkKind, NotchGeometry, Pattern};
use sc_constraints::Solution;
use sc_core::command::{ArtifactImpact, ArtifactStage};
use sc_geometry::{Allowance, Corner, Offset, Outline};
use sc_profiles::{GeometryRejection, Kind, Profile, Refusal, Resolve, State};
use sc_store::Value;

pub(super) const ALLOWANCE_FIELD: &str = "seam_allowance_policy";
pub(super) const KNIFE_FIELD: &str = "min_knife_radius_mm";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CutContour {
    Omitted,
    WithAllowance,
    Net,
}

impl CutContour {
    pub(super) fn plots_cut(self) -> bool {
        self != Self::Omitted
    }

    pub(super) fn allowance_record(self) -> Value {
        let token = match self {
            Self::Omitted => "open",
            Self::WithAllowance => "included_in_contour",
            Self::Net => "generated_downstream",
        };
        Value::Text(token.to_owned())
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

#[derive(Clone, Copy)]
pub(super) enum ProfileAllowance<'a> {
    Undeclared,
    Open(DxfFieldDecision<'a>, Resolve),
    Declared(DxfFieldDecision<'a>),
}

impl<'a> ProfileAllowance<'a> {
    pub(super) fn bind(profile: &'a Profile, stage: ArtifactStage) -> Result<Self, Refusal> {
        let Some(parameter) = optional_field(profile, ALLOWANCE_FIELD, Kind::Enum)? else {
            return Ok(Self::Undeclared);
        };
        let field = field_decision(parameter, stage, Some(ArtifactImpact::Allowance));
        if parameter.state == State::Unknown {
            let resolve = geometry_resolution(&field, "seam allowance policy")?;
            Ok(Self::Open(field, resolve))
        } else {
            Ok(Self::Declared(field))
        }
    }

    pub(super) fn select(
        self,
        solution: &Solution,
    ) -> Result<(CutContour, Option<(DxfFieldDecision<'a>, Value)>), Refusal> {
        match self {
            Self::Undeclared => Ok((CutContour::WithAllowance, None)),
            Self::Open(..) => Ok((CutContour::Omitted, None)),
            Self::Declared(mut field) => {
                let value = concrete_value(&mut field, Some(solution))?;
                let contour = match value.as_text() {
                    Some("included") => CutContour::WithAllowance,
                    Some("excluded") => CutContour::Net,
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

pub(super) fn select_cut_notches<'a>(
    profile: &'a Profile,
    drawing: &Pattern,
    stage: ArtifactStage,
    target_label: &str,
) -> Result<DraftGeometry<'a, NotchGeometry>, Refusal> {
    let affected: Vec<_> = drawing
        .pieces
        .iter()
        .filter_map(|piece| {
            let count = piece
                .marks
                .iter()
                .filter(|mark| matches!(mark.kind, MarkKind::SlitNotch | MarkKind::VNotch))
                .count();
            (count > 0).then_some((piece, Some(count)))
        })
        .collect();
    if affected.is_empty() {
        return Ok(DraftGeometry::Authored);
    }
    let Some(parameter) = optional_field(profile, NOTCH_FIELD, Kind::NotchSpec)? else {
        return Ok(DraftGeometry::Authored);
    };
    let field = field_decision(parameter, stage, Some(ArtifactImpact::Notch));
    match parameter.state {
        State::Unknown => {
            let resolve = geometry_resolution(&field, "notch geometry")?;
            Ok(DraftGeometry::Open(unresolved_record(
                &field,
                resolve,
                "notch_strokes_omitted",
                affected,
            )))
        }
        State::Choice => Err(format_refusal(
            &field,
            "profile_choice_unresolved",
            "select a concrete notch geometry before writing it",
        )),
        _ => {
            let (policy, value) = resolved_notch_geometry(&field, target_label)?;
            Ok(DraftGeometry::Resolved {
                policy,
                field,
                value: value.to_value(),
            })
        }
    }
}
