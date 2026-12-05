//! Cutting instructions bound to the named pieces of a native draft.
use super::{object, text, DeclarationScope};
use sc_artifacts::{DrawnPiece, Line, Pattern};
use sc_core::ontology::{AuthoredCutInstructions, AuthoredCutMirroring, CuttingSide, Handedness};
use sc_profiles::State;
use sc_store::Value;
use std::collections::BTreeMap;

struct Instructions {
    authored: AuthoredCutInstructions,
    name: String,
    size: String,
    quantity: u32,
}

pub(crate) struct CutScope {
    pub(crate) declaration: DeclarationScope,
    pub(crate) labels: BTreeMap<String, String>,
    pub(crate) folds: BTreeMap<String, Line>,
}

pub(crate) fn declared_cut_scope(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
    mut check_fold: impl FnMut(&str, &str) -> Result<Line, String>,
) -> Result<Option<CutScope>, String> {
    let rows = description
        .get("pieces")
        .and_then(Value::as_list)
        .ok_or("the draft must declare its pieces")?;
    let mut declared = BTreeMap::new();
    for row in rows.iter().filter_map(Value::as_object) {
        if let Some(instructions) = row.get("cut_instructions") {
            let name = row
                .get("name")
                .and_then(Value::as_text)
                .ok_or("the piece needs a name")?;
            declared.insert(name, instructions);
        }
    }
    if declared.is_empty() {
        return Ok(None);
    }

    let mut by_piece = BTreeMap::new();
    let mut unresolved_pieces = Vec::new();
    let mut folds = BTreeMap::new();
    for piece in &drawing.pieces {
        let Some(value) = declared.remove(piece.name.as_str()) else {
            unresolved_pieces.push(piece.name.clone());
            continue;
        };
        let field = format!("pieces[{}].cut_instructions", piece.name);
        let cut = Instructions::read(piece, value).map_err(|error| format!("{field}: {error}"))?;
        if let Some(edge) = &cut.authored.fold_edge {
            let fold = check_fold(&piece.name, edge)
                .map_err(|error| format!("{field}.fold_edge: {error}"))?;
            folds.insert(piece.name.clone(), fold);
        }
        by_piece.insert(piece.name.clone(), cut);
    }
    if let Some((&name, _)) = declared.first_key_value() {
        return Err(format!("cut instructions name no drawn piece {name}"));
    }
    for (name, cut) in &by_piece {
        if let AuthoredCutMirroring::Member { hand, companion } = &cut.authored.mirroring {
            let reciprocal = by_piece.get(companion).is_some_and(|other| {
                other.quantity == cut.quantity
                    && matches!(&other.authored.mirroring,
                        AuthoredCutMirroring::Member { hand: other_hand, companion: paired }
                        if paired == name && other_hand != hand)
            });
            if !reciprocal {
                return Err(format!(
                    "pieces[{name}].cut_instructions.mirroring needs a reciprocal {companion} with the opposite hand and equal quantity"
                ));
            }
        }
    }
    let labels = by_piece
        .iter()
        .map(|(name, cut)| (name.clone(), cut.printed_label()))
        .collect();
    let mut records: BTreeMap<_, _> = by_piece
        .into_iter()
        .map(|(name, cut)| (name, cut.into_record()))
        .collect();
    for name in &unresolved_pieces {
        records.insert(name.clone(), super::open());
    }
    let state = if unresolved_pieces.is_empty() {
        State::Known
    } else {
        State::Unknown
    };
    Ok(Some(CutScope {
        declaration: DeclarationScope {
            record: object([
                ("state", text(state.token())),
                ("design_revision", text(&drawing.revision)),
                ("pieces", Value::Object(records)),
            ]),
            unresolved: unresolved_pieces,
        },
        labels,
        folds,
    }))
}

impl Instructions {
    fn read(piece: &DrawnPiece, value: &Value) -> Result<Self, &'static str> {
        Ok(Self {
            authored: read_cut_instructions(value, &piece.name, &piece.size, piece.quantity)?,
            name: piece.name.clone(),
            size: piece.size.clone(),
            quantity: piece.quantity,
        })
    }

    fn into_record(self) -> Value {
        let AuthoredCutInstructions {
            cutting_side,
            mirroring,
            fold_edge,
            fabric,
            colorway,
        } = self.authored;
        let on_fold = fold_edge.is_some();
        let cutting_side = match cutting_side {
            CuttingSide::Face => "face",
            CuttingSide::WrongSide => "wrong_side",
        };
        object([
            ("state", text(State::Known.token())),
            ("cut_quantity", Value::Int(i64::from(self.quantity))),
            ("cutting_side", text(cutting_side)),
            ("mirroring", pairing_record(mirroring)),
            ("fold_edge", fold_edge.map_or(Value::Null, Value::Text)),
            ("cut_on_fold", Value::Bool(on_fold)),
            (
                "label",
                object([
                    ("name", Value::Text(self.name)),
                    ("size", Value::Text(self.size)),
                    ("fabric", Value::Text(fabric)),
                    ("colorway", Value::Text(colorway)),
                ]),
            ),
        ])
    }

    fn printed_label(&self) -> String {
        let side = match self.authored.cutting_side {
            CuttingSide::Face => "face up",
            CuttingSide::WrongSide => "wrong side up",
        };
        let mut label = format!(
            "{}, colorway {}, {side}",
            self.authored.fabric, self.authored.colorway
        );
        match &self.authored.mirroring {
            AuthoredCutMirroring::Single => {}
            AuthoredCutMirroring::MirroredPairs => {
                let per_hand = self.quantity / 2;
                label.push_str(&format!(", {per_hand} left, {per_hand} right"));
            }
            AuthoredCutMirroring::Member { hand, .. } => label.push_str(match hand {
                Handedness::Left => ", left",
                Handedness::Right => ", right",
            }),
        }
        if self.authored.fold_edge.is_some() {
            label.push_str(", place on fold");
        }
        label
    }
}

pub(crate) fn read_cut_instructions(
    value: &Value,
    name: &str,
    size: &str,
    quantity: u32,
) -> Result<AuthoredCutInstructions, &'static str> {
    let fields = value
        .as_object()
        .ok_or("cut_instructions must be an object")?;
    let cutting_side = match fields.get("cutting_side").and_then(Value::as_text) {
        Some("face") => CuttingSide::Face,
        Some("wrong_side") => CuttingSide::WrongSide,
        _ => return Err("give cutting_side as face or wrong_side"),
    };
    let mirroring = read_pairing(fields.get("mirroring"))?;
    if quantity == 0 {
        return Err("cut quantity must be positive");
    }
    if matches!(mirroring, AuthoredCutMirroring::MirroredPairs) && !quantity.is_multiple_of(2) {
        return Err("mirrored_pairs needs an even cut quantity");
    }
    let fold_edge = match fields.get("fold_edge") {
        Some(Value::Null) => None,
        Some(Value::Text(edge)) if !edge.trim().is_empty() => Some(edge.clone()),
        _ => return Err("give the named fold_edge or null for a piece cut flat"),
    };
    let label_text = |name| {
        fields
            .get(name)
            .and_then(Value::as_text)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_owned)
    };
    let fabric = label_text("fabric").ok_or("give the label's fabric")?;
    let colorway = label_text("colorway").ok_or("give the label's colorway")?;
    if name.trim().is_empty() || size.trim().is_empty() {
        return Err("the label needs a piece name and size");
    }
    if fields.len() != 5 {
        return Err("cut_instructions has cutting_side, mirroring, fold_edge, fabric and colorway");
    }
    Ok(AuthoredCutInstructions {
        cutting_side,
        mirroring,
        fold_edge,
        fabric,
        colorway,
    })
}

fn read_pairing(value: Option<&Value>) -> Result<AuthoredCutMirroring, &'static str> {
    match value {
        Some(Value::Text(mode)) if mode == "single" => Ok(AuthoredCutMirroring::Single),
        Some(Value::Text(mode)) if mode == "mirrored_pairs" => {
            Ok(AuthoredCutMirroring::MirroredPairs)
        }
        Some(Value::Object(pair)) if pair.len() == 2 => {
            let hand = match pair.get("handedness").and_then(Value::as_text) {
                Some("left") => Handedness::Left,
                Some("right") => Handedness::Right,
                _ => return Err("give handedness as left or right"),
            };
            let companion = pair
                .get("companion")
                .and_then(Value::as_text)
                .filter(|name| !name.trim().is_empty())
                .ok_or("give the companion piece name")?;
            Ok(AuthoredCutMirroring::Member {
                hand,
                companion: companion.to_owned(),
            })
        }
        _ => Err("give single, mirrored_pairs or a companion and handedness"),
    }
}

fn pairing_record(mirroring: AuthoredCutMirroring) -> Value {
    match mirroring {
        AuthoredCutMirroring::Single => text("single"),
        AuthoredCutMirroring::MirroredPairs => text("mirrored_pairs"),
        AuthoredCutMirroring::Member { hand, companion } => {
            let handedness = match hand {
                Handedness::Left => "left",
                Handedness::Right => "right",
            };
            object([
                ("handedness", text(handedness)),
                ("companion", Value::Text(companion)),
            ])
        }
    }
}
