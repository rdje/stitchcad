//! Factory Profile declarations consumed by artifact writers.
use sc_artifacts::{
    DrawnPiece, DxfAllowancePolicy, DxfArtifact, DxfDraftNotices, DxfError, DxfNotchPolicy,
    DxfShrinkagePolicy, Flattening, LineSemantics, MarkKind, Pattern,
};
use sc_constraints::{Origin, Solution, Value as Operand};
use sc_core::command::{
    ArtifactDisposition, ArtifactImpact, ArtifactInputState, ArtifactPolicy, ArtifactStage,
    DxfGrading, DxfTarget, ExportDxf,
};
use sc_core::ontology::SelectedProfilePin;
use sc_geometry::Offset;
use sc_profiles::{
    check_cutting_width, check_offset_knife_radius, check_sew_cutting_width,
    check_transformed_offset_knife_radius, notch_dimension_um, GeometryRejection, Kind,
    NotchContext, ParamValue, Parameter, Profile, Refusal, Resolve, Stage, State, SCHEMA_VERSION,
};
use sc_store::Value;
use std::cell::OnceCell;
use std::collections::BTreeMap;

mod composition;
mod cut;
mod hpgl;
mod logical_notches;
mod pdf;
mod shrinkage;
pub(crate) use composition::{compose_named_fields, DraftComposition};
use cut::CutContour;
pub(crate) use hpgl::{write_profile_hpgl, ProfilePlotPolicy};
use logical_notches::{prepare_logical_notches, requested_notch_context};
pub(crate) use pdf::write_profile_pdf;
use shrinkage::Shrinkage;

/// The three Factory Profile fields selecting the DXF unit, dialect and boundary layer mapping.
#[derive(Debug)]
pub struct DxfProfileInputs<'a> {
    profile: &'a Profile,
    target: DxfTarget,
    single_size: bool,
    units: &'a Parameter,
    version: &'a Parameter,
    cut_sew_swap: &'a Parameter,
}

/// How a blocked DXF format field obtains its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DxfFieldResolution {
    /// Follow the profile's authored resolution method.
    Observe(Resolve),
    /// Obtain the selection from the profile's constraint solver.
    SolveChoice,
}

/// The disposition of one DXF format declaration and its next resolution step.
#[derive(Clone, Copy, Debug)]
pub struct DxfFieldDecision<'a> {
    /// The original declaration, including its name, state, value and provenance.
    pub parameter: &'a Parameter,
    /// The artifact's disposition for this declaration and any required provenance badge.
    pub policy: ArtifactPolicy,
    /// The route to a concrete value for an open declaration.
    pub resolution: Option<DxfFieldResolution>,
}

pub(crate) struct DxfDraftPlan<'a> {
    fields: Vec<(DxfFieldDecision<'a>, Value)>,
    semantics: LineSemantics,
    allowance: DxfAllowancePolicy,
    open_allowance: Option<Value>,
    notch_context: Option<NotchContext>,
    stage: ArtifactStage,
}

impl DxfDraftPlan<'_> {
    pub(crate) fn contour(&self) -> CutContour {
        match self.allowance {
            DxfAllowancePolicy::IncludedInContour => CutContour::WithAllowance,
            DxfAllowancePolicy::GeneratedDownstream => CutContour::Net,
            DxfAllowancePolicy::Open => CutContour::Omitted,
        }
    }
}

pub(crate) enum DraftShrinkage<'a> {
    Undeclared,
    Open(DxfFieldDecision<'a>, Resolve),
    Resolved(DxfFieldDecision<'a>, &'a ParamValue, Shrinkage),
}

impl<'a> DraftShrinkage<'a> {
    pub(crate) fn bind(profile: &'a Profile, stage: ArtifactStage) -> Result<Self, Refusal> {
        let Some(parameter) = optional_field(profile, shrinkage::FIELD, Kind::Vec2f)? else {
            return Ok(Self::Undeclared);
        };
        if parameter.transformation_stage != Some(Stage::PostGradePreExport) {
            return Err(Refusal {
                code: "profile_stage_wrong",
                field: "parameters[shrinkage_xy_pct].transformation_stage".to_owned(),
                message: "material shrinkage needs the post_grade_pre_export stage".to_owned(),
            });
        }
        let field = field_decision(parameter, stage, Some(ArtifactImpact::Material));
        if parameter.state == State::Unknown {
            let resolve = geometry_resolution(&field, "material shrinkage")?;
            return Ok(Self::Open(field, resolve));
        }
        let Some(value @ ParamValue::Pair(x, y)) = parameter.value.as_ref() else {
            return Err(format_refusal(
                &field,
                "profile_field_missing",
                "record an X/Y shrinkage percentage pair",
            ));
        };
        Ok(Self::Resolved(field, value, Shrinkage::new(*x, *y)?))
    }

    pub(crate) fn check_cut_bends(
        &self,
        solution: &Solution,
        piece: &str,
        offset: &Offset,
    ) -> Result<(), GeometryRejection> {
        match self {
            Self::Resolved(_, _, scale) if !scale.is_identity() => {
                check_transformed_offset_knife_radius(solution, piece, offset, |radius| {
                    scale.radius_bounds(radius)
                })
            }
            _ => check_offset_knife_radius(solution, piece, offset),
        }
    }
}

enum DraftGeometry<'a, Policy> {
    Authored,
    Open(Value),
    Resolved {
        policy: Policy,
        field: DxfFieldDecision<'a>,
        value: Value,
    },
}

impl<'a, Policy> DraftGeometry<'a, Policy> {
    fn for_writer(
        self,
        authored: Policy,
        open: Policy,
        fields: &mut Vec<(DxfFieldDecision<'a>, Value)>,
    ) -> (Policy, Option<Value>) {
        match self {
            Self::Authored => (authored, None),
            Self::Open(record) => (open, Some(record)),
            Self::Resolved {
                policy,
                field,
                value,
            } => {
                fields.push((field, value));
                (policy, None)
            }
        }
    }
}

impl<'a> DxfProfileInputs<'a> {
    /// Borrows the format declarations from the exact selected profile for this request.
    ///
    /// The declarations retain their state, value and resolution path. An offered default
    /// remains part of its declaration. Binding also works when a required value is open.
    ///
    /// # Errors
    /// Refuses a different profile pin, an undeclared target or a missing, repeated or
    /// incorrectly typed format declaration.
    pub fn bind(request: &ExportDxf, profile: &'a Profile) -> Result<Self, Refusal> {
        Self::bind_format(
            request.selected_profile(),
            request.target(),
            matches!(request.grading(), DxfGrading::SingleSize),
            profile,
        )
    }

    pub(crate) fn bind_named(
        pin: &SelectedProfilePin,
        profile: &'a Profile,
    ) -> Result<Self, Refusal> {
        Self::bind_format(pin, DxfTarget::AamaNamedR12, true, profile)
    }

    fn bind_format(
        pin: &SelectedProfilePin,
        target: DxfTarget,
        single_size: bool,
        profile: &'a Profile,
    ) -> Result<Self, Refusal> {
        require_profile_pin(pin, profile, target.token())?;
        Self::format_fields(profile, target, single_size)
    }

    fn format_fields(
        profile: &'a Profile,
        target: DxfTarget,
        single_size: bool,
    ) -> Result<Self, Refusal> {
        let require = |name, kind| required_field(profile, name, kind);
        Ok(Self {
            profile,
            target,
            single_size,
            units: require("units", Kind::Enum)?,
            version: require("dxf_version_target", Kind::Enum)?,
            cut_sew_swap: require("cut_sew_swap", Kind::Bool)?,
        })
    }

    /// The receiver's coordinate unit declaration.
    #[must_use]
    pub const fn units(&self) -> &'a Parameter {
        self.units
    }

    /// The DXF dialect version declaration.
    #[must_use]
    pub const fn version(&self) -> &'a Parameter {
        self.version
    }

    /// The declaration selecting which boundary appears on the cut layer.
    #[must_use]
    pub const fn cut_sew_swap(&self) -> &'a Parameter {
        self.cut_sew_swap
    }

    /// Evaluates only the three DXF format inputs for this request, in declaration role order.
    ///
    /// Units follow the release matrix. The writer also needs a concrete dialect and boundary
    /// layer mapping to encode the file. A choice needs the solver's actual selection.
    #[must_use]
    pub fn format_decisions(&self, stage: ArtifactStage) -> [DxfFieldDecision<'a>; 3] {
        [
            field_decision(self.units, stage, Some(ArtifactImpact::Units)),
            field_decision(self.version, stage, None),
            field_decision(self.cut_sew_swap, stage, None),
        ]
    }

    /// Writes a single-size, named R12 draft using these profile format settings.
    ///
    /// The caller supplies the drawing and its flattening result. This checks serialization
    /// settings, applies the profile's export transformations and records uncertainty.
    /// The session export can check compensated bends using the source curves.
    ///
    /// # Errors
    /// Refuses an unsupported target, carriage, unit or version, an unresolved format field,
    /// a drawing the named writer cannot serialize, or compensation that needs a source-curve
    /// radius check when the caller supplied only a drawing.
    pub fn write_named_draft(
        &self,
        drawing: &Pattern,
        flattening: Flattening,
    ) -> Result<DxfArtifact, Refusal> {
        self.write_named_with_policy(drawing, flattening, ArtifactStage::Draft)
    }

    /// Checks the named DXF profile inputs used by the supplied drawing under production policy.
    ///
    /// Returns only the checked format and geometry decisions from the in-memory writer.
    /// The caller supplies the drawing, flattening and any required source geometry checks.
    ///
    /// # Errors
    /// Refuses a blocking profile field, an unsupported request or invalid drawing geometry.
    pub fn check_named_production_policy(
        &self,
        drawing: &Pattern,
        flattening: Flattening,
    ) -> Result<Value, Refusal> {
        require_release_references(drawing)?;
        let checked =
            self.write_named_with_policy(drawing, flattening, ArtifactStage::Production)?;
        production_policy_fields(&checked.record).map(Value::Object)
    }

    fn write_named_with_policy(
        &self,
        drawing: &Pattern,
        flattening: Flattening,
        stage: ArtifactStage,
    ) -> Result<DxfArtifact, Refusal> {
        let shrinkage = if drawing.pieces.is_empty() {
            DraftShrinkage::Undeclared
        } else {
            DraftShrinkage::bind(self.profile, stage)?
        };
        let plan = self.plan_draft(drawing, None, None, stage)?;
        self.write_draft(
            drawing,
            flattening,
            None,
            &shrinkage,
            &DraftComposition::default(),
            plan,
        )
    }

    pub(crate) fn plan_draft(
        &self,
        drawing: &Pattern,
        solution: Option<&Solution>,
        notch_context: Option<&Value>,
        stage: ArtifactStage,
    ) -> Result<DxfDraftPlan<'a>, Refusal> {
        if self.target != DxfTarget::AamaNamedR12 || !self.single_size {
            return Err(Refusal {
                code: "dialect_unregistered",
                field: "target".to_owned(),
                message: "this draft writer needs dxf-aama-named and a single size".to_owned(),
            });
        }
        let [mut units, mut version, mut swap] = self.format_decisions(stage);
        let unit = concrete_value(&mut units, solution)?;
        require_token(&units, &unit, "mm")?;
        let dialect = concrete_value(&mut version, solution)?;
        require_token(&version, &dialect, "r12")?;
        let Value::Bool(swap_value) = concrete_value(&mut swap, solution)? else {
            return Err(format_refusal(
                &swap,
                "profile_type_mismatch",
                "a boolean is required",
            ));
        };
        let semantics = if swap_value {
            LineSemantics::SewAsCut
        } else {
            LineSemantics::CutAsCut
        };
        let mut fields = vec![
            (units, unit),
            (version, dialect),
            (swap, Value::Bool(swap_value)),
        ];
        let (allowance, open_allowance) = self
            .bind_allowance(drawing, semantics, stage, solution)?
            .for_writer(
                DxfAllowancePolicy::IncludedInContour,
                DxfAllowancePolicy::Open,
                &mut fields,
            );
        Ok(DxfDraftPlan {
            fields,
            semantics,
            allowance,
            open_allowance,
            notch_context: if stage == ArtifactStage::Production {
                Some(NotchContext::Production)
            } else {
                requested_notch_context(notch_context)
            },
            stage,
        })
    }

    pub(crate) fn write_draft(
        &self,
        drawing: &Pattern,
        flattening: Flattening,
        solution: Option<&Solution>,
        shrinkage: &DraftShrinkage<'_>,
        composition: &DraftComposition,
        plan: DxfDraftPlan<'a>,
    ) -> Result<DxfArtifact, Refusal> {
        let contour = plan.contour();
        let DxfDraftPlan {
            mut fields,
            semantics,
            allowance,
            open_allowance,
            notch_context,
            stage,
        } = plan;
        let composed_values: BTreeMap<_, _> = composition
            .notch_fields()
            .map(|name| (name, OnceCell::new()))
            .collect();
        let composed_notch = |name: &str| {
            let Some(cell) = composed_values.get(name) else {
                return Ok(None);
            };
            cell.get_or_init(|| composition.compose_notch(self.profile, name))
                .as_ref()
                .map(Option::as_ref)
                .map_err(Clone::clone)
        };
        let notch_parameter = if allowance == DxfAllowancePolicy::IncludedInContour
            && drawing
                .pieces
                .iter()
                .any(|piece| authored_notch_count(piece) > 0)
        {
            composed_notch(composition::NOTCH_FIELD)?.map(|(parameter, _)| parameter)
        } else {
            None
        };
        let (notches, open_notches) = self
            .bind_notches(drawing, allowance, notch_parameter, stage)?
            .for_writer(DxfNotchPolicy::Authored, DxfNotchPolicy::Open, &mut fields);
        let logical = if contour == CutContour::WithAllowance {
            prepare_logical_notches(drawing, notch_context, |bindings, context| {
                self.profile
                    .notch_artifact_scope_using(bindings, context, stage, |parameter| {
                        Ok(composed_notch(&parameter.name)?
                            .map_or(parameter, |(selected, _)| selected))
                    })
            })?
        } else {
            None
        };
        let (open_shrinkage, shrinkage_policy, compensated) = match *shrinkage {
            DraftShrinkage::Undeclared => (None, DxfShrinkagePolicy::Undeclared, None),
            DraftShrinkage::Open(field, resolve) => {
                let record = unresolved_record(
                    &field,
                    resolve,
                    "shrinkage_compensation_omitted",
                    drawing.pieces.iter().map(|piece| (piece, None)).collect(),
                );
                (Some(record), DxfShrinkagePolicy::Open, None)
            }
            DraftShrinkage::Resolved(field, value, scale) => {
                fields.push((field, value.to_value()));
                let compensated = if scale.is_identity() {
                    None
                } else {
                    if contour.plots_cut()
                        && solution.is_none()
                        && self
                            .profile
                            .parameters
                            .iter()
                            .any(|field| field.name == "min_knife_radius_mm")
                    {
                        return Err(Refusal {
                            code: "profile_shrinkage_radius_unchecked",
                            field: "parameters[min_knife_radius_mm].value".to_owned(),
                            message: "checking compensated bends needs the source cut curves from the session".to_owned(),
                        });
                    }
                    Some(scale.drawing(
                        drawing,
                        flattening,
                        contour == CutContour::WithAllowance,
                        |kind| {
                            match kind {
                                MarkKind::ProfileNotch(bindings) => logical
                                    .as_ref()
                                    .is_some_and(|notches| notches.draws(bindings)),
                                _ => notches != DxfNotchPolicy::Open,
                            }
                        },
                    )?)
                };
                (None, DxfShrinkagePolicy::Compensated, compensated)
            }
        };
        let (drawing, flattening) = compensated
            .as_ref()
            .map_or((drawing, flattening), |(drawing, achieved)| {
                (drawing, *achieved)
            });
        if let Some(solution) = solution {
            let width = match contour {
                CutContour::Omitted => Ok(()),
                CutContour::WithAllowance => check_cutting_width(solution, drawing),
                CutContour::Net => check_sew_cutting_width(solution, drawing),
            };
            width.map_err(|error| Refusal {
                code: "profile_dxf_draft",
                field: error.fields.join(", "),
                message: error.message,
            })?;
        }
        let notices = DxfDraftNotices {
            assumptions: logical.as_ref().is_some_and(|notches| notches.assumed)
                || fields
                    .iter()
                    .any(|(field, _)| field.policy.disposition() == ArtifactDisposition::Badge)
                || solution.is_some_and(|solved| {
                    solved
                        .selections
                        .iter()
                        .any(|field| field.origin == Origin::Assumed)
                }),
            preferences: logical.as_ref().is_some_and(|notches| notches.preferred)
                || fields
                    .iter()
                    .any(|(field, _)| field.policy.preference_badge())
                || solution.is_some_and(|solved| {
                    solved.selections.iter().any(|field| {
                        matches!(
                            field.origin,
                            Origin::PreferenceHeld | Origin::PreferenceOverridden(_)
                        )
                    })
                }),
            notches,
            allowance,
            shrinkage: shrinkage_policy,
        };
        let written = if let Some(notches) = &logical {
            sc_artifacts::write_dxf_draft_with_logical_notches(
                drawing,
                semantics,
                flattening,
                notices,
                &notches.geometry,
            )
        } else {
            sc_artifacts::write_dxf_draft(drawing, semantics, flattening, notices)
        };
        let mut artifact = written.map_err(|error| {
            let field = match error {
                DxfError::BadNotch { .. } => "parameters[notch_geometry]",
                DxfError::BadLogicalNotch { .. } => "notch",
                _ => "drawing",
            };
            draft_refusal(field, error.to_string())
        })?;
        let unresolved_fields = [open_notches, open_allowance, open_shrinkage]
            .into_iter()
            .flatten()
            .collect();
        self.add_profile_record(
            &mut artifact,
            fields,
            solution,
            unresolved_fields,
            logical.map(|notches| notches.record),
        )?;
        let notch_records = composed_values
            .into_iter()
            .filter_map(|(name, value)| {
                let Some(Ok(Some((_, record)))) = value.into_inner() else {
                    return None;
                };
                Some((name.to_owned(), record))
            })
            .collect();
        composition.add_to(&mut artifact, notch_records)?;
        Ok(artifact)
    }

    fn add_profile_record(
        &self,
        artifact: &mut DxfArtifact,
        fields: Vec<(DxfFieldDecision<'_>, Value)>,
        solution: Option<&Solution>,
        unresolved_fields: Vec<Value>,
        logical_notches: Option<Value>,
    ) -> Result<(), Refusal> {
        let policy_map: BTreeMap<String, Value> = fields
            .into_iter()
            .map(|(field, value)| (field.parameter.name.clone(), format_record(&field, value)))
            .collect();
        let candidate_fields = solution.map(|solution| {
            scalar_candidate_fields(self.profile, solution, |name| policy_map.contains_key(name))
        });
        let format_record = factory_format_record(self.profile, policy_map);
        let Value::Object(mut record) = sc_store::parse(&artifact.record)
            .map_err(|error| draft_refusal("record", error.to_string()))?
        else {
            return Err(draft_refusal(
                "record",
                "the DXF record must be an object".to_owned(),
            ));
        };
        record.insert("factory_format".to_owned(), format_record);
        if let Some(fields) = candidate_fields {
            record.insert("factory_candidate_fields".to_owned(), Value::Object(fields));
        }
        if !unresolved_fields.is_empty() {
            record.insert(
                "factory_unresolved_fields".to_owned(),
                Value::List(unresolved_fields),
            );
        }
        if let Some(notches) = logical_notches {
            record.insert("factory_logical_notches".to_owned(), notches);
        }
        artifact.record = Value::Object(record).to_text();
        Ok(())
    }

    fn bind_notches<'draft>(
        &'draft self,
        drawing: &Pattern,
        allowance: DxfAllowancePolicy,
        composed: Option<&'draft Parameter>,
        stage: ArtifactStage,
    ) -> Result<DraftGeometry<'draft, DxfNotchPolicy>, Refusal> {
        if allowance != DxfAllowancePolicy::IncludedInContour {
            return Ok(DraftGeometry::Authored);
        }
        let affected: Vec<_> = drawing
            .pieces
            .iter()
            .filter_map(|piece| {
                let count = authored_notch_count(piece);
                (count > 0).then_some((piece, Some(count)))
            })
            .collect();
        if affected.is_empty() {
            return Ok(DraftGeometry::Authored);
        }
        let parameter = if let Some(composed) = composed {
            Some(composed)
        } else {
            optional_field(self.profile, composition::NOTCH_FIELD, Kind::NotchSpec)?
        };
        let Some(parameter) = parameter else {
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
                let (policy, value) = resolved_notch_geometry(&field, "named draft")?;
                Ok(DraftGeometry::Resolved {
                    policy,
                    field,
                    value: value.to_value(),
                })
            }
        }
    }

    fn bind_allowance(
        &self,
        drawing: &Pattern,
        semantics: LineSemantics,
        stage: ArtifactStage,
        solution: Option<&Solution>,
    ) -> Result<DraftGeometry<'a, DxfAllowancePolicy>, Refusal> {
        if drawing.pieces.is_empty() {
            return Ok(DraftGeometry::Authored);
        }
        let Some(parameter) = optional_field(self.profile, "seam_allowance_policy", Kind::Enum)?
        else {
            return Ok(DraftGeometry::Authored);
        };
        let mut field = field_decision(parameter, stage, Some(ArtifactImpact::Allowance));
        if parameter.state == State::Unknown {
            let resolve = geometry_resolution(&field, "seam allowance policy")?;
            let affected = drawing
                .pieces
                .iter()
                .map(|piece| (piece, Some(notch_count(piece))))
                .collect();
            return Ok(DraftGeometry::Open(unresolved_record(
                &field,
                resolve,
                "cut_boundary_and_notch_strokes_omitted",
                affected,
            )));
        }
        let value = concrete_value(&mut field, solution)?;
        let policy = match value.as_text() {
            Some("included") => DxfAllowancePolicy::IncludedInContour,
            Some("excluded") if semantics == LineSemantics::SewAsCut => {
                DxfAllowancePolicy::GeneratedDownstream
            }
            Some("excluded") => {
                return Err(format_refusal(
                    &field,
                    "dialect_unregistered",
                    "Downstream allowance needs the sew boundary on CUT. Set cut_sew_swap or choose included allowance.",
                ));
            }
            _ => {
                return Err(format_refusal(
                    &field,
                    "profile_type_mismatch",
                    "choose included or excluded allowance",
                ))
            }
        };
        Ok(DraftGeometry::Resolved {
            policy,
            field,
            value,
        })
    }
}

fn resolved_notch_geometry<'a>(
    field: &DxfFieldDecision<'a>,
    draft: &str,
) -> Result<(sc_artifacts::NotchGeometry, &'a ParamValue), Refusal> {
    let Some(value @ ParamValue::Notch(notch)) = field.parameter.value.as_ref() else {
        return Err(format_refusal(
            field,
            "profile_field_missing",
            "The draft needs recorded notch geometry.",
        ));
    };
    if !matches!(notch.code.as_str(), "slit" | "V") {
        return Err(format_refusal(
            field,
            "dialect_notch_geometry_unavailable",
            &format!("The {draft} cannot draw the {} notch yet.", notch.code),
        ));
    }
    let depth_um = notch_dimension_um(notch.depth_mm).ok_or_else(|| {
        format_refusal(
            field,
            "profile_notch_depth_invalid",
            "The notch depth must round to a positive micrometre length within the drawing range.",
        )
    })?;
    let geometry = if notch.code == "V" {
        let width_path = "parameters[notch_geometry].value.width_mm";
        let width = notch.width_mm.ok_or_else(|| Refusal {
            code: "profile_field_missing",
            field: width_path.to_owned(),
            message: "Record a width for the V notch.".to_owned(),
        })?;
        let width_um = notch_dimension_um(width).ok_or_else(|| Refusal {
            code: "profile_notch_width_invalid",
            field: width_path.to_owned(),
            message: "The notch width must round to a positive micrometre length within the drawing range.".to_owned(),
        })?;
        sc_artifacts::NotchGeometry::V { depth_um, width_um }
    } else {
        sc_artifacts::NotchGeometry::Slit { depth_um }
    };
    Ok((geometry, value))
}

fn require_profile_pin(
    pin: &SelectedProfilePin,
    profile: &Profile,
    target: &str,
) -> Result<(), Refusal> {
    let pin = pin.definition();
    for (field, selected, actual) in [
        (
            "profile_id",
            pin.profile_id.as_str(),
            profile.profile_id.as_str(),
        ),
        (
            "schema_version",
            pin.schema_version.as_str(),
            SCHEMA_VERSION,
        ),
        (
            "content_version",
            pin.content_version.as_str(),
            &profile.content_version.to_string(),
        ),
    ] {
        if selected != actual {
            return Err(Refusal {
                code: "profile_pin_mismatch",
                field: field.to_owned(),
                message: format!("selected {selected}, received {actual}"),
            });
        }
    }
    require_profile_target(profile, target)
}

fn require_profile_target(profile: &Profile, target: &str) -> Result<(), Refusal> {
    if !profile.accepts.iter().any(|accepted| accepted == target) {
        return Err(Refusal {
            code: "profile_target_not_accepted",
            field: "accepts".to_owned(),
            message: format!("the selected profile does not accept {target}"),
        });
    }
    Ok(())
}

fn format_policy_stages(target: &str) -> &'static [(&'static str, ArtifactStage)] {
    match target {
        sc_artifacts::TARGET | sc_artifacts::HPGL_TARGET => &[
            ("draft", ArtifactStage::Draft),
            ("production", ArtifactStage::Production),
        ],
        sc_artifacts::PDF_TARGET => &[
            ("preview", ArtifactStage::Preview),
            ("production", ArtifactStage::Production),
        ],
        _ => &[],
    }
}

pub(crate) fn profile_format_options(profile: &Profile) -> Vec<Value> {
    profile
        .accepts
        .iter()
        .filter_map(|target| {
            let stages = format_policy_stages(target);
            (!stages.is_empty()).then(|| {
                Value::Object(BTreeMap::from([
                    ("target".to_owned(), Value::Text(target.clone())),
                    (
                        "stages".to_owned(),
                        Value::List(
                            stages
                                .iter()
                                .map(|(name, _)| Value::Text((*name).to_owned()))
                                .collect(),
                        ),
                    ),
                ]))
            })
        })
        .collect()
}

/// Explains the required format fields shared with each registered writer, before solving or drawing.
pub(crate) fn inspect_profile_format_policy(
    profile: &Profile,
    target: &str,
    stage: &str,
) -> Result<Value, Refusal> {
    let unsupported = || Refusal {
        code: "profile_format_policy_unsupported",
        field: "target/stage".to_owned(),
        message: "choose a named DXF or HPGL draft, a PDF preview, or a production target"
            .to_owned(),
    };
    let artifact_stage = format_policy_stages(target)
        .iter()
        .find_map(|&(name, kind)| (name == stage).then_some(kind))
        .ok_or_else(unsupported)?;
    require_profile_target(profile, target)?;
    let decisions = match target {
        sc_artifacts::TARGET => {
            DxfProfileInputs::format_fields(profile, DxfTarget::AamaNamedR12, true)?
                .format_decisions(artifact_stage)
                .to_vec()
        }
        sc_artifacts::HPGL_TARGET => vec![hpgl::format_decision(profile, artifact_stage)?],
        sc_artifacts::PDF_TARGET => vec![pdf::format_decision(profile, artifact_stage)?],
        _ => return Err(unsupported()),
    };
    let fields = decisions
        .into_iter()
        .map(|field| {
            let next = match field.resolution {
                Some(DxfFieldResolution::Observe(resolve)) => {
                    Value::Text(resolve.token().to_owned())
                }
                Some(DxfFieldResolution::SolveChoice) => Value::Text("solve_choice".to_owned()),
                None => Value::Null,
            };
            Value::Object(BTreeMap::from([
                ("parameter".to_owned(), field.parameter.to_value()),
                (
                    "disposition".to_owned(),
                    Value::Text(field.policy.disposition().token().to_owned()),
                ),
                (
                    "preference_badge".to_owned(),
                    Value::Bool(field.policy.preference_badge()),
                ),
                ("resolution".to_owned(), next),
            ]))
        })
        .collect();
    Ok(Value::Object(BTreeMap::from([
        (
            "profile_id".to_owned(),
            Value::Text(profile.profile_id.clone()),
        ),
        (
            "content_version".to_owned(),
            Value::Text(profile.content_version.to_string()),
        ),
        ("target".to_owned(), Value::Text(target.to_owned())),
        ("stage".to_owned(), Value::Text(stage.to_owned())),
        ("format_fields".to_owned(), Value::List(fields)),
    ])))
}

fn optional_field<'a>(
    profile: &'a Profile,
    name: &str,
    kind: Kind,
) -> Result<Option<&'a Parameter>, Refusal> {
    if profile.parameters.iter().any(|field| field.name == name) {
        required_field(profile, name, kind).map(Some)
    } else {
        Ok(None)
    }
}

fn geometry_resolution(field: &DxfFieldDecision<'_>, label: &str) -> Result<Resolve, Refusal> {
    if field.policy.disposition() == ArtifactDisposition::Block {
        return Err(format_refusal(
            field,
            "release_unknown_blocking",
            &format!("ask a person to record the {label}"),
        ));
    }
    field.parameter.resolve.ok_or_else(|| {
        format_refusal(
            field,
            "profile_state_conflict",
            &format!("record how to resolve the {label}"),
        )
    })
}

fn notch_count(piece: &DrawnPiece) -> usize {
    piece
        .marks
        .iter()
        .filter(|mark| mark.kind.is_cut_notch())
        .count()
}

fn authored_notch_count(piece: &DrawnPiece) -> usize {
    piece
        .marks
        .iter()
        .filter(|mark| matches!(mark.kind, MarkKind::VNotch | MarkKind::SlitNotch))
        .count()
}

fn unresolved_record(
    decision: &DxfFieldDecision<'_>,
    resolve: Resolve,
    effect: &str,
    mut affected: Vec<(&DrawnPiece, Option<usize>)>,
) -> Value {
    affected.sort_unstable_by(|(left, _), (right, _)| {
        (&left.name, &left.size).cmp(&(&right.name, &right.size))
    });
    let pieces = affected
        .into_iter()
        .map(|(piece, count)| {
            let mut item = BTreeMap::from([
                ("piece".to_owned(), Value::Text(piece.name.clone())),
                ("size".to_owned(), Value::Text(piece.size.clone())),
            ]);
            if let Some(count) = count {
                item.insert(
                    "marks_omitted".to_owned(),
                    Value::Int(i64::try_from(count).unwrap_or(i64::MAX)),
                );
            }
            Value::Object(item)
        })
        .collect();
    let mut record = BTreeMap::from([
        (
            "field".to_owned(),
            Value::Text(format!("parameters[{}]", decision.parameter.name)),
        ),
        (
            "state".to_owned(),
            Value::Text(decision.parameter.state.token().to_owned()),
        ),
        (
            "resolve".to_owned(),
            Value::Text(resolve.token().to_owned()),
        ),
        (
            "disposition".to_owned(),
            Value::Text(decision.policy.disposition().token().to_owned()),
        ),
        ("effect".to_owned(), Value::Text(effect.to_owned())),
        ("affected_pieces".to_owned(), Value::List(pieces)),
    ]);
    if let Some(stage) = decision.parameter.transformation_stage {
        record.insert(
            "transformation_stage".to_owned(),
            Value::Text(stage.token().to_owned()),
        );
    }
    Value::Object(record)
}

fn draft_refusal(field: &str, message: String) -> Refusal {
    Refusal {
        code: "dxf_draft_refused",
        field: field.to_owned(),
        message,
    }
}

pub(crate) fn require_release_references(drawing: &Pattern) -> Result<(), Refusal> {
    if drawing.repairs.is_empty() {
        return Ok(());
    }
    let carriers: Vec<_> = drawing
        .repairs
        .iter()
        .map(|repair| repair.carrier.as_str())
        .collect();
    Err(Refusal {
        code: "release_reference_repair",
        field: "drawing.repairs".to_owned(),
        message: format!(
            "repair these drawing references before checking production inputs: {}",
            carriers.join("; ")
        ),
    })
}

pub(crate) fn production_policy_fields(record: &str) -> Result<BTreeMap<String, Value>, Refusal> {
    let refused = |message| Refusal {
        code: "release_policy_record_invalid",
        field: "record".to_owned(),
        message,
    };
    let Value::Object(mut record) =
        sc_store::parse(record).map_err(|error| refused(error.to_string()))?
    else {
        return Err(refused("the artifact record must be an object".to_owned()));
    };
    record.insert(
        "artifact_policy_stage".to_owned(),
        Value::Text("production".to_owned()),
    );
    Ok(record)
}

fn format_refusal(field: &DxfFieldDecision<'_>, code: &'static str, message: &str) -> Refusal {
    Refusal {
        code,
        field: format!("parameters[{}].value", field.parameter.name),
        message: message.to_owned(),
    }
}

fn concrete_value(
    field: &mut DxfFieldDecision<'_>,
    solution: Option<&Solution>,
) -> Result<Value, Refusal> {
    if let Some(solution) = solution {
        if field.parameter.state == State::Choice {
            field.policy =
                ArtifactPolicy::evaluate(ArtifactStage::Draft, ArtifactInputState::Known);
            field.resolution = None;
        }
        if field.policy.disposition() != ArtifactDisposition::Block {
            let selection = solution
                .selections
                .iter()
                .find(|selection| selection.name == field.parameter.name);
            return selection
                .map(|selection| operand_value(&selection.value))
                .ok_or_else(|| {
                    format_refusal(
                        field,
                        "profile_choice_unresolved",
                        "the checked candidate needs a format value",
                    )
                });
        }
    }
    if field.policy.disposition() == ArtifactDisposition::Block {
        let message = match field.resolution {
            Some(DxfFieldResolution::Observe(Resolve::AskHuman)) => {
                "ask a person to record the value"
            }
            Some(DxfFieldResolution::SolveChoice) => {
                "select a concrete value with the profile solver"
            }
            None => "record how to resolve this value",
        };
        let code = if field.parameter.name == "cut_sew_swap" {
            "dialect_line_semantics_unresolved"
        } else if field.resolution == Some(DxfFieldResolution::SolveChoice) {
            "profile_choice_unresolved"
        } else {
            "release_unknown_blocking"
        };
        return Err(format_refusal(field, code, message));
    }
    field
        .parameter
        .value
        .as_ref()
        .and_then(scalar_parameter_value)
        .ok_or_else(|| {
            format_refusal(
                field,
                "profile_field_missing",
                "a concrete format value is required",
            )
        })
}

fn scalar_parameter_value(value: &ParamValue) -> Option<Value> {
    match value {
        ParamValue::Bool(value) => Some(Value::Bool(*value)),
        ParamValue::Symbol(value) => Some(Value::Text(value.clone())),
        ParamValue::Number(value) => Some(Value::Text(value.to_string())),
        _ => None,
    }
}

fn scalar_candidate_fields(
    profile: &Profile,
    solution: &Solution,
    already_recorded: impl Fn(&str) -> bool,
) -> BTreeMap<String, Value> {
    solution
        .selections
        .iter()
        .filter(|selection| !already_recorded(&selection.name))
        .filter_map(|selection| {
            let parameter = profile
                .parameters
                .iter()
                .find(|parameter| parameter.name == selection.name)?;
            let mut decision = field_decision(parameter, ArtifactStage::Draft, None);
            if selection.origin == Origin::Selected {
                decision.policy =
                    ArtifactPolicy::evaluate(ArtifactStage::Draft, ArtifactInputState::Known);
            }
            Some((
                selection.name.clone(),
                format_record(&decision, operand_value(&selection.value)),
            ))
        })
        .collect()
}

fn operand_value(value: &Operand) -> Value {
    match value {
        Operand::Bool(value) => Value::Bool(*value),
        Operand::Symbol(value) => Value::Text(value.clone()),
        Operand::Number(value) => Value::Text(value.to_string()),
    }
}

fn require_token(
    field: &DxfFieldDecision<'_>,
    value: &Value,
    expected: &str,
) -> Result<(), Refusal> {
    match value {
        Value::Text(value) if value == expected => Ok(()),
        Value::Text(value) => Err(format_refusal(
            field,
            "dialect_unregistered",
            &format!("the named R12 draft needs {expected}, but the profile holds {value}"),
        )),
        _ => Err(format_refusal(
            field,
            "profile_type_mismatch",
            "a format token is required",
        )),
    }
}

fn factory_format_record(profile: &Profile, fields: BTreeMap<String, Value>) -> Value {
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
    ]))
}

fn format_record(field: &DxfFieldDecision<'_>, value: Value) -> Value {
    let preference = if field.parameter.state == State::Preference {
        field
            .parameter
            .value
            .as_ref()
            .and_then(scalar_parameter_value)
            .filter(|preferred| preferred != &value)
    } else {
        None
    };
    let mut entry = BTreeMap::from([
        (
            "disposition".to_owned(),
            Value::Text(field.policy.disposition().token().to_owned()),
        ),
        (
            "preference_badge".to_owned(),
            Value::Bool(field.policy.preference_badge()),
        ),
        (
            "state".to_owned(),
            Value::Text(field.parameter.state.token().to_owned()),
        ),
        ("value".to_owned(), value),
    ]);
    if let Some(preferred) = preference {
        entry.insert("preferred_value".to_owned(), preferred);
    }
    if let Some(stage) = field.parameter.transformation_stage {
        entry.insert(
            "transformation_stage".to_owned(),
            Value::Text(stage.token().to_owned()),
        );
    }
    if let Some(provenance) = &field.parameter.provenance {
        entry.insert("provenance".to_owned(), Value::Text(provenance.clone()));
    }
    if !field.parameter.evidence.is_empty() {
        entry.insert(
            "evidence".to_owned(),
            Value::List(
                field
                    .parameter
                    .evidence
                    .iter()
                    .cloned()
                    .map(Value::Text)
                    .collect(),
            ),
        );
    }
    Value::Object(entry)
}

fn field_decision(
    parameter: &Parameter,
    stage: ArtifactStage,
    impact: Option<ArtifactImpact>,
) -> DxfFieldDecision<'_> {
    let resolution = match parameter.state {
        State::Unknown => parameter.resolve.map(DxfFieldResolution::Observe),
        State::Choice => Some(DxfFieldResolution::SolveChoice),
        State::Known | State::Assumed | State::Preference => None,
    };
    DxfFieldDecision {
        parameter,
        policy: parameter.artifact_policy(stage, impact),
        resolution,
    }
}

fn required_field<'a>(
    profile: &'a Profile,
    name: &str,
    kind: Kind,
) -> Result<&'a Parameter, Refusal> {
    let refuse = |code, suffix, message| Refusal {
        code,
        field: format!("parameters[{name}]{suffix}"),
        message,
    };
    let mut matching = profile
        .parameters
        .iter()
        .filter(|parameter| parameter.name == name);
    let field = matching.next().ok_or_else(|| {
        refuse(
            "profile_field_missing",
            "",
            format!("declare {name} for this export"),
        )
    })?;
    if matching.next().is_some() {
        return Err(refuse(
            "profile_parameter_repeated",
            "",
            format!("declare {name} once for this export"),
        ));
    }
    if field.kind != kind {
        return Err(refuse(
            "profile_type_mismatch",
            ".type",
            format!(
                "{name} expects {}, found {}",
                kind.token(),
                field.kind.token()
            ),
        ));
    }
    Ok(field)
}
