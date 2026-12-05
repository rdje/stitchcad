//! Structural candidate Pieces for the exact drawing and its source ledger.
use super::{assembly_layers, Fields, PieceBoundary};
use crate::release_manifest::declared_material_scope;
use sc_artifacts::{DrawnPiece, Pattern};
use sc_core::ontology::{
    AuthoredCutMirroring, AuthoredDeclaration, EntityId, IdentityLedger, LabelText, Mirroring,
    Piece, PieceDefinition, PieceInventory,
};
use std::collections::BTreeMap;

pub(super) fn structural_inventory(
    pattern: &Pattern,
    description: &Fields,
    boundaries: &[PieceBoundary],
    ledger: &IdentityLedger,
) -> Result<PieceInventory, String> {
    if pattern.pieces.len() != boundaries.len() {
        return Err("the drawing and boundary rows have different counts".to_owned());
    }
    declared_material_scope(pattern, description)?;
    let layers = assembly_layers(description)?;
    let identities: BTreeMap<_, _> = boundaries
        .iter()
        .filter_map(|boundary| {
            let row = &boundary.authored;
            row.id.map(|id| (row.name.as_str(), id))
        })
        .collect();
    let pieces = pattern
        .pieces
        .iter()
        .zip(boundaries)
        .map(|(drawn, boundary)| {
            let piece = || {
                let layer = layers
                    .get(&drawn.name)
                    .copied()
                    .ok_or("give an assembly layer")?;
                let definition = piece_definition(drawn, boundary, &identities, layer)?;
                Piece::new(definition, ledger).map_err(|error| error.to_string())
            };
            piece().map_err(|error| format!("{}: {error}", drawn.name))
        })
        .collect::<Result<Vec<_>, _>>()?;
    PieceInventory::new(pieces).map_err(|error| error.to_string())
}

fn piece_definition(
    drawn: &DrawnPiece,
    boundary: &PieceBoundary,
    identities: &BTreeMap<&str, EntityId>,
    layer_index: i32,
) -> Result<PieceDefinition, String> {
    let row = &boundary.authored;
    if row.name != drawn.name {
        return Err("the drawing and boundary row have different piece names".to_owned());
    }
    let id = row.id.ok_or("no saved piece identity")?;
    let AuthoredDeclaration::Declared(cut) = &row.cut_instructions else {
        return Err("give valid cut instructions".to_owned());
    };
    let AuthoredDeclaration::Declared(material) = &row.material else {
        return Err("give a material assignment or an explicit unresolved reason".to_owned());
    };
    let fold_edge = match cut.fold_edge.as_deref() {
        Some(name) => Some(
            boundary
                .fold_edge
                .ok_or_else(|| format!("no current fold edge for {name}"))?,
        ),
        None => None,
    };
    let segments = boundary
        .segments
        .iter()
        .copied()
        .collect::<Option<Vec<_>>>()
        .ok_or("a boundary segment has no saved edge identity")?;
    if !drawn.internal.is_empty() {
        return Err("the construction lines have no saved edge identities".to_owned());
    }
    let mirroring = match &cut.mirroring {
        AuthoredCutMirroring::Single => Mirroring::Single,
        AuthoredCutMirroring::MirroredPairs => Mirroring::MirroredPairs,
        AuthoredCutMirroring::Member { hand, companion } => Mirroring::PairMember {
            handedness: *hand,
            companion: identities
                .get(companion.as_str())
                .copied()
                .ok_or_else(|| format!("pair companion {companion} has no saved identity"))?,
        },
    };
    Ok(PieceDefinition {
        id,
        boundary: segments,
        holes: Vec::new(),
        construction_lines: Vec::new(),
        quantity: row.quantity,
        mirroring,
        cut_on_fold: fold_edge.is_some(),
        fold_edges: fold_edge.into_iter().collect(),
        cutting_side: cut.cutting_side,
        material: material.clone(),
        layer_index,
        label: LabelText {
            name: row.name.clone(),
            size: drawn.size.clone(),
            fabric: cut.fabric.clone(),
            colorway: cut.colorway.clone(),
        },
    })
}
