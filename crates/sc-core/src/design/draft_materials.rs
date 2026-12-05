//! The native draft appends one width and four flag declarations per authored material.
use crate::{
    ontology::{Material, MaterialInventory},
    value::{
        CanonicalInputTarget, CanonicalInputs, LengthDeclaration, LengthState,
        ScalarInputDeclaration, ScalarInputKind, ScalarInputState,
    },
};

pub(crate) struct DraftMaterialBase<'a> {
    pub(crate) lengths: &'a [LengthDeclaration],
    pub(crate) scalars: &'a [ScalarInputDeclaration],
    pub(crate) materials: &'a [Material],
}

impl<'a> DraftMaterialBase<'a> {
    pub(crate) fn checked(
        canonical: &'a CanonicalInputs,
        inventory: &'a MaterialInventory,
        draft_count: usize,
    ) -> Option<Self> {
        let materials = inventory.materials();
        let lengths = canonical.lengths();
        let scalars = canonical.scalars();
        let (materials, draft_materials) =
            materials.split_at_checked(materials.len().checked_sub(draft_count)?)?;
        let (lengths, widths) =
            lengths.split_at_checked(lengths.len().checked_sub(draft_count)?)?;
        let flag_count = draft_count.checked_mul(4)?;
        let (scalars, flags) = scalars.split_at_checked(scalars.len().checked_sub(flag_count)?)?;
        let (flags, []) = flags.as_chunks::<4>() else {
            return None;
        };
        for ((material, width), flags) in draft_materials.iter().zip(widths).zip(flags) {
            let definition = material.definition();
            if definition.width != CanonicalInputTarget::Length(width.id())
                || width.source() != definition.source
                || !matches!(width.state(), LengthState::Unknown { .. })
                || definition.shrinkage.is_some()
            {
                return None;
            }
            for (target, flag) in [
                definition.nap,
                definition.directional_print,
                definition.striped,
                definition.checked,
            ]
            .into_iter()
            .zip(flags)
            {
                if target
                    != (CanonicalInputTarget::Scalar {
                        declaration: flag.id(),
                        kind: ScalarInputKind::Boolean,
                    })
                    || flag.kind() != ScalarInputKind::Boolean
                    || flag.source() != definition.source
                    || !matches!(flag.state(), ScalarInputState::Unknown { .. })
                {
                    return None;
                }
            }
        }
        Some(Self {
            lengths,
            scalars,
            materials,
        })
    }
}
