//! Cutting instructions bound to the named pieces of a native draft.
use super::{object, text, DeclarationScope};
use sc_artifacts::{DrawnPiece, Line, Pattern};
use sc_core::ontology::{CuttingSide, Handedness, LabelText};
use sc_profiles::State;
use sc_store::Value;
use std::collections::BTreeMap;

enum Pairing {
    Single,
    MirroredPairs,
    Member { hand: Handedness, companion: String },
}

struct Instructions {
    cutting_side: CuttingSide,
    pairing: Pairing,
    fold_edge: Option<String>,
    label: LabelText,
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
        if let Some(edge) = &cut.fold_edge {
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
        if let Pairing::Member { hand, companion } = &cut.pairing {
            let reciprocal = by_piece.get(companion).is_some_and(|other| {
                other.quantity == cut.quantity
                    && matches!(&other.pairing, Pairing::Member { hand: other_hand, companion: paired }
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
        let fields = value
            .as_object()
            .ok_or("cut_instructions must be an object")?;
        let cutting_side = match fields.get("cutting_side").and_then(Value::as_text) {
            Some("face") => CuttingSide::Face,
            Some("wrong_side") => CuttingSide::WrongSide,
            _ => return Err("give cutting_side as face or wrong_side"),
        };
        let pairing = Pairing::read(fields.get("mirroring"))?;
        if piece.quantity == 0 {
            return Err("cut quantity must be positive");
        }
        if matches!(pairing, Pairing::MirroredPairs) && !piece.quantity.is_multiple_of(2) {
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
        let label = LabelText {
            name: piece.name.clone(),
            size: piece.size.clone(),
            fabric: label_text("fabric").ok_or("give the label's fabric")?,
            colorway: label_text("colorway").ok_or("give the label's colorway")?,
        };
        if label.name.trim().is_empty() || label.size.trim().is_empty() {
            return Err("the label needs a piece name and size");
        }
        if fields.len() != 5 {
            return Err(
                "cut_instructions has cutting_side, mirroring, fold_edge, fabric and colorway",
            );
        }
        Ok(Self {
            cutting_side,
            pairing,
            fold_edge,
            label,
            quantity: piece.quantity,
        })
    }

    fn into_record(self) -> Value {
        let on_fold = self.fold_edge.is_some();
        let cutting_side = match self.cutting_side {
            CuttingSide::Face => "face",
            CuttingSide::WrongSide => "wrong_side",
        };
        object([
            ("state", text(State::Known.token())),
            ("cut_quantity", Value::Int(i64::from(self.quantity))),
            ("cutting_side", text(cutting_side)),
            ("mirroring", self.pairing.into_record()),
            ("fold_edge", self.fold_edge.map_or(Value::Null, Value::Text)),
            ("cut_on_fold", Value::Bool(on_fold)),
            (
                "label",
                object([
                    ("name", Value::Text(self.label.name)),
                    ("size", Value::Text(self.label.size)),
                    ("fabric", Value::Text(self.label.fabric)),
                    ("colorway", Value::Text(self.label.colorway)),
                ]),
            ),
        ])
    }

    fn printed_label(&self) -> String {
        let side = match self.cutting_side {
            CuttingSide::Face => "face up",
            CuttingSide::WrongSide => "wrong side up",
        };
        let mut label = format!(
            "{}, colorway {}, {side}",
            self.label.fabric, self.label.colorway
        );
        match &self.pairing {
            Pairing::Single => {}
            Pairing::MirroredPairs => {
                let per_hand = self.quantity / 2;
                label.push_str(&format!(", {per_hand} left, {per_hand} right"));
            }
            Pairing::Member { hand, .. } => label.push_str(match hand {
                Handedness::Left => ", left",
                Handedness::Right => ", right",
            }),
        }
        if self.fold_edge.is_some() {
            label.push_str(", place on fold");
        }
        label
    }
}

impl Pairing {
    fn read(value: Option<&Value>) -> Result<Self, &'static str> {
        match value {
            Some(Value::Text(mode)) if mode == "single" => Ok(Self::Single),
            Some(Value::Text(mode)) if mode == "mirrored_pairs" => Ok(Self::MirroredPairs),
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
                Ok(Self::Member {
                    hand,
                    companion: companion.to_owned(),
                })
            }
            _ => Err("give single, mirrored_pairs or a companion and handedness"),
        }
    }

    fn into_record(self) -> Value {
        match self {
            Self::Single => text("single"),
            Self::MirroredPairs => text("mirrored_pairs"),
            Self::Member { hand, companion } => {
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
}
