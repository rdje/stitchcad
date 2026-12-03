//! Text and its reserved space in a plotter draft.

use super::{project_point, HpglDraftNotice, HpglError};
use crate::{DrawnPiece, Text};
use sc_geometry::Point;
use std::fmt::Write as _;

// SI uses centimetres. Reserve more space than the nominal 2 by 3 mm characters.
pub(super) const LABEL_SETUP: &str = "LO1;SI0.2,0.3;DT;";
const CHARACTER_ADVANCE_UM: i64 = 4_000;
const LABEL_ASCENT_UM: i64 = 6_000;
const LABEL_DESCENT_UM: i64 = 1_000;
const HEADER_STEP_UM: i64 = 8_000;

pub(super) struct Labels(Vec<Text>);

impl Labels {
    pub(super) fn for_piece(
        piece: &DrawnPiece,
        [left, top]: [i64; 2],
        assumed_pens: bool,
        notices: &[HpglDraftNotice],
        checked_cut_label: Option<&str>,
    ) -> Result<Self, HpglError> {
        let mut labels = Vec::new();
        if checked_cut_label.is_none() {
            labels.clone_from(&piece.labels);
            labels.sort_unstable();
        }
        let mut top = top;
        let mut add = |text| -> Result<(), HpglError> {
            top += HEADER_STEP_UM;
            let at = Point::new(left, top).map_err(|_| HpglError::CoordinateRange)?;
            labels.push(Text { at, text });
            Ok(())
        };
        add(format!(
            "{}  SIZE {}  QTY {}",
            piece.name, piece.size, piece.quantity
        ))?;
        if let Some(label) = checked_cut_label {
            add(label.to_owned())?;
        }
        add("DRAFT - UNAPPROVED".to_owned())?;
        if assumed_pens {
            add("ASSUMED PEN MAP".to_owned())?;
        }
        for notice in notices {
            add(notice.label().to_owned())?;
        }
        if labels
            .iter()
            .any(|label| !label.text.bytes().all(|byte| matches!(byte, b' '..=b'~')))
        {
            return Err(HpglError::LabelEncoding(piece.name.clone()));
        }
        Ok(Self(labels))
    }

    pub(super) fn include_in_bounds(
        &self,
        [mut left, mut bottom]: [i64; 2],
        [mut right, mut top]: [i64; 2],
    ) -> Result<([i64; 2], [i64; 2]), HpglError> {
        for label in &self.0 {
            let advance = i64::try_from(label.text.len())
                .ok()
                .and_then(|length| length.checked_mul(CHARACTER_ADVANCE_UM))
                .ok_or(HpglError::CoordinateRange)?;
            let limit = label
                .at
                .x()
                .checked_add(advance)
                .ok_or(HpglError::CoordinateRange)?;
            let high = Point::new(limit, label.at.y() + LABEL_ASCENT_UM)
                .map_err(|_| HpglError::CoordinateRange)?;
            let low = Point::new(label.at.x(), label.at.y() - LABEL_DESCENT_UM)
                .map_err(|_| HpglError::CoordinateRange)?;
            left = left.min(low.x());
            bottom = bottom.min(low.y());
            right = right.max(high.x());
            top = top.max(high.y());
        }
        Ok(([left, bottom], [right, top]))
    }

    pub(super) fn project(
        self,
        origin: [i64; 2],
        placement: [i64; 2],
        achieved: &mut i64,
    ) -> Result<Vec<PlotLabel>, HpglError> {
        self.0
            .into_iter()
            .map(|label| {
                let (at, error) = project_point(label.at, origin, placement)?;
                *achieved = (*achieved).max(error);
                Ok(PlotLabel {
                    at,
                    text: label.text,
                })
            })
            .collect()
    }
}

pub(super) struct PlotLabel {
    at: [i64; 2],
    text: String,
}

impl PlotLabel {
    pub(super) fn append_to(&self, out: &mut String) {
        let [x, y] = self.at;
        let _ = write!(out, "PU{x},{y};LB{}\u{3};", self.text);
    }
}
