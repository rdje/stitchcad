//! Notion counts matched to the physical placements represented by a native drawing.
use super::{object, text, DeclarationScope};
use crate::draft::Lengths;
use sc_artifacts::{ButtonPair, Pattern, PdfHookAndBar, PdfZipper};
use sc_profiles::State;
use sc_store::Value;
use std::collections::BTreeMap;

mod fasteners;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Button,
    CentredZipper,
    HookAndBar,
}

impl Kind {
    fn from_token(token: &str) -> Option<Self> {
        match token {
            "button" => Some(Self::Button),
            "centred_zipper" => Some(Self::CentredZipper),
            "hook_and_bar" => Some(Self::HookAndBar),
            _ => None,
        }
    }

    const fn token(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::CentredZipper => "centred_zipper",
            Self::HookAndBar => "hook_and_bar",
        }
    }

    const fn count_requirement(self) -> &'static str {
        match self {
            Self::Button => "needs one button for the placed pair",
            Self::CentredZipper => "needs one zipper for the two placed sides",
            Self::HookAndBar => "needs one hook-and-bar set for the placed pair",
        }
    }
}

struct Placement<'a> {
    name: &'a str,
    kind: Kind,
    pieces: [&'a str; 2],
    geometry: Geometry<'a>,
}

enum Geometry<'a> {
    Button(&'a ButtonPair),
    Zipper(fasteners::Zipper<'a>),
    HookAndBar(fasteners::HookAndBar<'a>),
}

pub(crate) struct NotionScope {
    pub(crate) declaration: DeclarationScope,
    pub(crate) buttons: Vec<ButtonPair>,
    pub(crate) zippers: Vec<PdfZipper>,
    pub(crate) hooks_and_bars: Vec<PdfHookAndBar>,
}

pub(crate) fn notion_scope<'lengths>(
    drawing: &Pattern,
    description: &BTreeMap<String, Value>,
    evaluated_lengths: impl FnOnce() -> Result<&'lengths Lengths, String>,
) -> Result<Option<NotionScope>, String> {
    let fasteners = fasteners::placements(drawing, description, evaluated_lengths)?;
    let authored = description
        .get("release_notions")
        .map(|value| {
            value
                .as_list()
                .ok_or("release_notions must list the closure notions")
        })
        .transpose()?;
    if authored.is_none() && drawing.buttons.is_empty() && fasteners.is_empty() {
        return Ok(None);
    }

    let mut declared = BTreeMap::new();
    for (index, item) in authored.unwrap_or_default().iter().enumerate() {
        let (closure, kind, quantity) =
            read_item(item).map_err(|error| format!("release_notions[{index}]: {error}"))?;
        if declared.insert(closure, (kind, quantity)).is_some() {
            return Err(format!(
                "release_notions lists the closure {closure} more than once"
            ));
        }
    }
    let copies: BTreeMap<_, _> = drawing
        .pieces
        .iter()
        .map(|piece| (piece.name.as_str(), piece.quantity))
        .collect();
    let mut unresolved = Vec::new();
    let mut items = BTreeMap::new();
    let mut placed_buttons = Vec::new();
    let mut zippers = Vec::new();
    let mut hooks_and_bars = Vec::new();
    let buttons = drawing.buttons.iter().map(|button| Placement {
        name: &button.name,
        kind: Kind::Button,
        pieces: [&button.button_piece, &button.hole_piece],
        geometry: Geometry::Button(button),
    });
    for placement in buttons.chain(fasteners) {
        let Placement {
            name,
            kind,
            pieces: [a, b],
            geometry,
        } = placement;
        let a_copies = copies
            .get(a)
            .ok_or_else(|| format!("{name} names a missing piece {a}"))?;
        let b_copies = copies
            .get(b)
            .ok_or_else(|| format!("{name} names a missing piece {b}"))?;
        let single_pair = *a_copies == 1 && *b_copies == 1;
        let quantity = if let Some((declared_kind, quantity)) = declared.remove(name) {
            if declared_kind != kind {
                return Err(format!(
                    "release_notions[{name}] must use kind {}",
                    kind.token()
                ));
            }
            Some(quantity)
        } else {
            None
        };
        if single_pair && quantity.is_some_and(|quantity| quantity != 1) {
            return Err(format!(
                "release_notions[{name}] {}",
                kind.count_requirement()
            ));
        }
        let state = if single_pair && quantity.is_some() {
            State::Known
        } else {
            unresolved.push(name.to_owned());
            State::Unknown
        };
        let geometry = match geometry {
            Geometry::Button(button) => {
                if state == State::Known {
                    placed_buttons.push(button.clone());
                }
                button.to_value()
            }
            Geometry::Zipper(zipper) => {
                if state == State::Known {
                    zippers.push(zipper.pdf(name));
                }
                zipper.to_value()
            }
            Geometry::HookAndBar(hardware) => {
                if state == State::Known {
                    hooks_and_bars.push(hardware.pdf(name));
                }
                hardware.to_value()
            }
        };
        let mut record = BTreeMap::from([
            ("state".to_owned(), text(state.token())),
            ("kind".to_owned(), text(kind.token())),
            (
                "quantity".to_owned(),
                quantity.map_or(Value::Null, Value::Int),
            ),
            (
                "expected_quantity".to_owned(),
                if single_pair {
                    Value::Int(1)
                } else {
                    Value::Null
                },
            ),
            ("placement".to_owned(), geometry),
        ]);
        if !single_pair {
            record.insert("reason".to_owned(), text("physical_copy_unresolved"));
        }
        if items
            .insert(name.to_owned(), Value::Object(record))
            .is_some()
        {
            return Err(format!("more than one closure is named {name}"));
        }
    }
    if let Some((&name, _)) = declared.first_key_value() {
        return Err(format!("release_notions names no placed closure {name}"));
    }
    let state = if unresolved.is_empty() {
        State::Known
    } else {
        State::Unknown
    };
    Ok(Some(NotionScope {
        declaration: DeclarationScope {
            record: object([
                ("state", text(state.token())),
                ("design_revision", text(&drawing.revision)),
                ("items", Value::Object(items)),
            ]),
            unresolved,
        },
        buttons: placed_buttons,
        zippers,
        hooks_and_bars,
    }))
}

fn read_item(value: &Value) -> Result<(&str, Kind, i64), &'static str> {
    let fields = value
        .as_object()
        .ok_or("a notion declaration must be an object")?;
    let kind = fields
        .get("kind")
        .and_then(Value::as_text)
        .and_then(Kind::from_token)
        .ok_or("select button, centred_zipper or hook_and_bar for a native notion declaration")?;
    let closure = fields
        .get("closure")
        .and_then(Value::as_text)
        .filter(|name| !name.trim().is_empty())
        .ok_or("give the placed closure's name")?;
    let quantity = fields
        .get("quantity")
        .and_then(Value::as_int)
        .filter(|quantity| *quantity > 0)
        .ok_or("give the notion quantity as a positive integer")?;
    if fields.len() != 3 {
        return Err("a notion declaration has kind, closure and quantity");
    }
    Ok((closure, kind, quantity))
}
