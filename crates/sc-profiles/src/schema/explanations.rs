use super::{ParamValue, Parameter, Profile, State};
use crate::decimal_text;
use sc_constraints::TemplatePart;

impl Profile {
    /// Renders a rule's template using the current Factory Profile values and field labels.
    ///
    /// Unobserved facts appear as "not known" and unselected choices as "not selected".
    /// Returns `None` if the rule ID or one of its template fields cannot be resolved.
    #[must_use]
    pub fn explain_rule(&self, id: &str) -> Option<String> {
        let rule = self.rules.iter().find(|rule| rule.id == id)?;
        let parameter = |name: &str| self.parameters.iter().find(|field| field.name == name);
        let mut sentence = String::new();
        for part in &rule.template {
            match part {
                TemplatePart::Text(text) => sentence.push_str(text),
                TemplatePart::Label(name) => sentence.push_str(label(&parameter(name)?.name)?),
                TemplatePart::ValueOf(name) => sentence.push_str(&value_label(parameter(name)?)?),
            }
        }
        Some(sentence)
    }
}

pub(super) fn label(name: &str) -> Option<&'static str> {
    Some(match name {
        "seam_allowance_policy" => "seam allowance policy",
        "notch_geometry" => "notch geometry",
        "sample_notch_geometry" => "sample notch",
        "notch_encoding" => "notch encoding",
        "units" => "export units",
        "dxf_version_target" => "DXF version",
        "spline_policy" => "curve export policy",
        "shrinkage_xy_pct" => "shrinkage compensation",
        "max_cutting_width_mm" => "maximum cutting width",
        "piece_block_required" => "piece blocks required",
        "cut_sew_swap" => "cut and sew line swap",
        "hpgl_pens" => "plotter pen assignment",
        "min_knife_radius_mm" => "minimum knife radius",
        _ => return None,
    })
}

pub(super) fn value_label(parameter: &Parameter) -> Option<String> {
    match (parameter.state, parameter.value.as_ref()) {
        (State::Unknown, _) => Some("not known".to_owned()),
        (State::Choice | State::Preference, None) => Some("not selected".to_owned()),
        (_, Some(ParamValue::Bool(value))) => Some(if *value { "yes" } else { "no" }.to_owned()),
        (_, Some(ParamValue::Symbol(token))) => symbol_label(token).map(str::to_owned),
        (_, Some(ParamValue::Number(value)))
            if matches!(
                parameter.name.as_str(),
                "max_cutting_width_mm" | "min_knife_radius_mm"
            ) =>
        {
            let value = decimal_text(*value).unwrap_or_else(|| value.to_string());
            Some(format!("{value} mm"))
        }
        _ => None,
    }
}

pub(super) fn symbol_label(token: &str) -> Option<&'static str> {
    Some(match token {
        "mm" => "millimetres",
        "cm" => "centimetres",
        "included" => "included",
        "excluded" => "excluded",
        "r12" => "R12",
        "r13" => "R13",
        "r2000" => "R2000",
        "explode_bulge" => "explode into bulged polylines",
        "flatten_chord_0.1mm" => "flatten to a 0.1 mm chord tolerance",
        "coded_point" => "coded point",
        "drawn_geometry" => "drawn notch geometry",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{label, symbol_label};
    use crate::PARAMETERS;

    #[test]
    fn registered_fields_and_choices_have_rule_labels() {
        for spec in PARAMETERS {
            assert!(
                label(spec.name).is_some(),
                "missing label for {}",
                spec.name
            );
            for token in spec.tokens {
                assert!(
                    symbol_label(token).is_some(),
                    "missing label for {} choice {token}",
                    spec.name
                );
            }
        }
    }
}
