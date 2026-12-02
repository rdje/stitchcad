use super::DraftShrinkage;
use sc_constraints::Solution;
use sc_geometry::{Allowance, Corner, Offset, Outline};
use sc_profiles::GeometryRejection;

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
