use super::{entry, id_is_good, texts_value, Kind, ParamValue, Parameter, Reader};
use crate::parse_decimal;
use sc_constraints::{
    Comparison, Expr, Linear, Rational, Rule, Scope, Status, TemplatePart, Value as Operand,
    AST_VERSION,
};
use sc_store::Value;
use std::collections::{BTreeMap, BTreeSet};

type Fields = BTreeMap<String, Value>;

// Keep even the deepest allowed expression within the file parser's 64 levels.
const MAX_EXPRESSION_DEPTH: usize = 28;
const RULE_FIELDS: &[&str] = &[
    "ast_version",
    "id",
    "scope",
    "status",
    "provenance",
    "template",
    "condition",
];

pub(super) fn read(
    reader: &mut Reader,
    value: &Value,
    parameters: &[Parameter],
    accepts: &[String],
) -> Vec<Rule> {
    let Some(items) = value.as_list() else {
        reader.malformed("constraints_ast", "a list of typed rules");
        return Vec::new();
    };
    let mut syntax = RuleReader {
        reader,
        parameters,
        accepts,
    };
    let mut seen = BTreeSet::new();
    let mut rules = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let at = format!("constraints_ast[{index}]");
        if let Some(rule) = syntax.rule(item, &at, &mut seen) {
            rules.push(rule);
        }
    }
    rules
}

struct RuleReader<'a, 'p> {
    reader: &'a mut Reader,
    parameters: &'p [Parameter],
    accepts: &'p [String],
}

impl<'p> RuleReader<'_, 'p> {
    fn rule(&mut self, value: &Value, at: &str, seen: &mut BTreeSet<String>) -> Option<Rule> {
        let fields = self.reader.fields(value, at, RULE_FIELDS)?;
        let version_at = format!("{at}.ast_version");
        if let Some(version) = self.reader.required(fields, "ast_version", &version_at) {
            if version.as_int() != Some(i64::from(AST_VERSION)) {
                self.reader.refuse(
                    "profile_constraint_version",
                    &version_at,
                    format!("this reads constraint AST version {AST_VERSION}"),
                );
            }
        }
        let id_at = format!("{at}.id");
        let id = self.reader.text(fields, "id", &id_at);
        if let Some(id) = &id {
            if !id_is_good(id) {
                self.reader.malformed(
                    &id_at,
                    "a lowercase rule id using letters, digits and dashes",
                );
            } else if !seen.insert(id.clone()) {
                self.reader.refuse(
                    "profile_constraint_duplicate",
                    &id_at,
                    "this rule id is already listed".to_owned(),
                );
            }
        }
        let scope_at = format!("{at}.scope");
        let scope = self
            .reader
            .required(fields, "scope", &scope_at)
            .and_then(|value| self.scope(value, &scope_at));
        let status_at = format!("{at}.status");
        let status = match self.reader.text(fields, "status", &status_at).as_deref() {
            Some("hard") => Some(Status::Hard),
            Some("soft") => Some(Status::Soft),
            Some(_) => {
                self.reader.malformed(&status_at, "\"hard\" or \"soft\"");
                None
            }
            None => None,
        };
        let provenance_at = format!("{at}.provenance");
        let provenance = self
            .reader
            .required(fields, "provenance", &provenance_at)
            .map(|value| self.reader.texts(value, &provenance_at))
            .unwrap_or_default();
        let template_at = format!("{at}.template");
        let mut template = Vec::new();
        if let Some(items) = self.list(fields, "template", at) {
            if items.is_empty() {
                self.reader
                    .malformed(&template_at, "a template with at least one part");
            }
            for (index, item) in items.iter().enumerate() {
                if let Some(part) = self.template_part(item, &format!("{template_at}[{index}]")) {
                    template.push(part);
                }
            }
        }
        let condition = self.subexpr(fields, "condition", at, 0);
        Some(Rule {
            id: id?,
            scope: scope?,
            status: status?,
            provenance,
            template,
            condition: condition?,
        })
    }

    fn scope(&mut self, value: &Value, at: &str) -> Option<Scope> {
        if value.as_text() == Some("profile") {
            return Some(Scope::Profile);
        }
        let fields = self.reader.fields(value, at, &["artifact"])?;
        let field = format!("{at}.artifact");
        let target = self.reader.text(fields, "artifact", &field)?;
        if self.accepts.contains(&target) {
            Some(Scope::Artifact(target))
        } else {
            self.reader.refuse(
                "profile_constraint_scope",
                &field,
                "choose an artifact listed in accepts".to_owned(),
            );
            None
        }
    }

    fn template_part(&mut self, value: &Value, at: &str) -> Option<TemplatePart> {
        let fields = self
            .reader
            .fields(value, at, &["text", "label", "value_of"])?;
        if fields.len() != 1 {
            self.reader
                .malformed(at, "one text, label or value_of part");
            return None;
        }
        if let Some(value) = fields.get("text") {
            return match value.as_text() {
                Some(text) if !text.is_empty() => Some(TemplatePart::Text(text.to_owned())),
                _ => {
                    self.reader
                        .malformed(&format!("{at}.text"), "text that is not empty");
                    None
                }
            };
        }
        if fields.contains_key("label") {
            return self
                .parameter(fields, "label", at)
                .map(|param| TemplatePart::Label(param.name.clone()));
        }
        if fields.contains_key("value_of") {
            return self
                .scalar(fields, "value_of", at)
                .map(|param| TemplatePart::ValueOf(param.name.clone()));
        }
        None
    }

    fn parameter(&mut self, fields: &Fields, name: &str, at: &str) -> Option<&'p Parameter> {
        let field = format!("{at}.{name}");
        let token = self.reader.text(fields, name, &field)?;
        let found = self
            .parameters
            .iter()
            .find(|parameter| parameter.name == token);
        if found.is_none() {
            self.reader.refuse(
                "profile_constraint_parameter",
                &field,
                "choose a parameter declared in this profile".to_owned(),
            );
        }
        found
    }

    fn scalar(&mut self, fields: &Fields, name: &str, at: &str) -> Option<&'p Parameter> {
        let parameter = self.parameter(fields, name, at)?;
        if matches!(parameter.kind, Kind::Bool | Kind::Enum | Kind::F32) {
            Some(parameter)
        } else {
            self.reader.refuse(
                "profile_constraint_type",
                &format!("{at}.{name}"),
                format!("{} requires a scalar profile parameter", parameter.name),
            );
            None
        }
    }

    fn list<'v>(&mut self, fields: &'v Fields, name: &str, at: &str) -> Option<&'v [Value]> {
        let field = format!("{at}.{name}");
        let value = self.reader.required(fields, name, &field)?;
        let items = value.as_list();
        if items.is_none() {
            self.reader.malformed(&field, "a list");
        }
        items
    }

    fn operand(&mut self, parameter: &Parameter, value: &Value, at: &str) -> Option<Operand> {
        let operand = match (parameter.kind, value) {
            (Kind::Bool, Value::Bool(value)) => Some(Operand::Bool(*value)),
            (Kind::Enum, Value::Text(token))
                if parameter
                    .domain
                    .iter()
                    .any(|item| matches!(item, ParamValue::Symbol(symbol) if symbol == token)) =>
            {
                Some(Operand::Symbol(token.clone()))
            }
            (Kind::F32, _) => return self.exact(value, at).map(Operand::Number),
            _ => None,
        };
        if operand.is_none() {
            self.reader.refuse(
                "profile_constraint_type",
                at,
                format!("expected a value in the {} domain", parameter.name),
            );
        }
        operand
    }

    fn exact(&mut self, value: &Value, at: &str) -> Option<Rational> {
        let number = match value {
            Value::Int(number) => Some(Rational::int(*number)),
            Value::Text(text) => parse_decimal(text).or_else(|| {
                let (numerator, denominator) = text.split_once('/')?;
                let denominator = denominator.parse::<i64>().ok()?;
                (denominator > 0).then_some(())?;
                Rational::new(numerator.parse().ok()?, denominator)
            }),
            _ => None,
        };
        if number.is_none() {
            self.reader.malformed(
                at,
                "a whole number, exact decimal text or a fraction such as \"1/3\"",
            );
        }
        number
    }

    fn subexpr(&mut self, fields: &Fields, name: &str, at: &str, depth: usize) -> Option<Expr> {
        let field = format!("{at}.{name}");
        let value = self.reader.required(fields, name, &field)?;
        self.expr(value, &field, depth)
    }

    fn expr(&mut self, value: &Value, at: &str, depth: usize) -> Option<Expr> {
        if depth > MAX_EXPRESSION_DEPTH {
            self.reader.refuse(
                "profile_constraint_depth",
                at,
                format!("the condition exceeds {MAX_EXPRESSION_DEPTH} nested levels"),
            );
            return None;
        }
        let Some(fields) = value.as_object() else {
            self.reader.malformed(at, "a typed condition object");
            return None;
        };
        let op_at = format!("{at}.op");
        let op = self.reader.text(fields, "op", &op_at)?;
        let allowed: &[&str] = match op.as_str() {
            "is" => &["op", "parameter", "value"],
            "one_of" => &["op", "parameter", "values"],
            "same" => &["op", "left", "right"],
            "compare" => &["op", "relation", "left", "right"],
            "not" => &["op", "condition"],
            "all" | "any" => &["op", "conditions"],
            "implies" => &["op", "if", "then"],
            _ => {
                self.reader.refuse(
                    "profile_constraint_operator",
                    &op_at,
                    "choose a condition operator: is, one_of, same, compare, not, all, any, implies"
                        .to_owned(),
                );
                return None;
            }
        };
        self.reader.fields(value, at, allowed)?;
        Some(match op.as_str() {
            "is" => {
                let parameter = self.scalar(fields, "parameter", at);
                let field = format!("{at}.value");
                let value = self.reader.required(fields, "value", &field);
                let parameter = parameter?;
                Expr::Is(
                    parameter.name.clone(),
                    self.operand(parameter, value?, &field)?,
                )
            }
            "one_of" => {
                let parameter = self.scalar(fields, "parameter", at);
                let values = self.list(fields, "values", at);
                let parameter = parameter?;
                let operands = values?
                    .iter()
                    .enumerate()
                    .filter_map(|(index, value)| {
                        self.operand(parameter, value, &format!("{at}.values[{index}]"))
                    })
                    .collect();
                Expr::OneOf(parameter.name.clone(), operands)
            }
            "same" => {
                let left = self.scalar(fields, "left", at);
                let right = self.scalar(fields, "right", at);
                let (left, right) = (left?, right?);
                if left.kind != right.kind {
                    self.reader.refuse(
                        "profile_constraint_type",
                        &format!("{at}.right"),
                        "both parameters need the same kind".to_owned(),
                    );
                }
                Expr::Same(left.name.clone(), right.name.clone())
            }
            "compare" => self.compare(fields, at)?,
            "not" => Expr::Not(Box::new(self.subexpr(
                fields,
                "condition",
                at,
                depth + 1,
            )?)),
            "all" | "any" => {
                let conditions = self
                    .list(fields, "conditions", at)?
                    .iter()
                    .enumerate()
                    .filter_map(|(index, item)| {
                        self.expr(item, &format!("{at}.conditions[{index}]"), depth + 1)
                    })
                    .collect();
                if op == "all" {
                    Expr::All(conditions)
                } else {
                    Expr::Any(conditions)
                }
            }
            "implies" => {
                let premise = self.subexpr(fields, "if", at, depth + 1);
                let consequence = self.subexpr(fields, "then", at, depth + 1);
                Expr::Implies(Box::new(premise?), Box::new(consequence?))
            }
            _ => return None,
        })
    }

    fn compare(&mut self, fields: &Fields, at: &str) -> Option<Expr> {
        let relation_at = format!("{at}.relation");
        let relation = self
            .reader
            .text(fields, "relation", &relation_at)
            .and_then(|token| {
                let relation = COMPARISONS
                    .iter()
                    .find_map(|(name, cmp)| (*name == token).then_some(*cmp));
                if relation.is_none() {
                    self.reader
                        .malformed(&relation_at, "one of eq, ne, lt, le, gt or ge");
                }
                relation
            });
        let left_at = format!("{at}.left");
        let right_at = format!("{at}.right");
        let left = self
            .reader
            .required(fields, "left", &left_at)
            .and_then(|value| self.linear(value, &left_at));
        let right = self
            .reader
            .required(fields, "right", &right_at)
            .and_then(|value| self.linear(value, &right_at));
        let (left, right) = (left?, right?);
        if let (Some(left), Some(right)) = (linear_unit(&left), linear_unit(&right)) {
            if left != right {
                self.reader.refuse(
                    "profile_constraint_units",
                    at,
                    "both sums need the same unit".to_owned(),
                );
            }
        }
        Some(Expr::Compare(relation?, left, right))
    }

    fn linear(&mut self, value: &Value, at: &str) -> Option<Linear> {
        let fields = self
            .reader
            .fields(value, at, &["terms", "constant", "unit"])?;
        let constant_at = format!("{at}.constant");
        let constant = self
            .reader
            .required(fields, "constant", &constant_at)
            .and_then(|value| self.exact(value, &constant_at));
        let unit_at = format!("{at}.unit");
        let unit = if fields.contains_key("unit") {
            let unit = self.reader.text(fields, "unit", &unit_at);
            if unit
                .as_deref()
                .is_some_and(|unit| !matches!(unit, "mm" | "cm"))
            {
                self.reader.malformed(&unit_at, "\"mm\" or \"cm\"");
            }
            unit
        } else {
            None
        };
        let mut terms = Vec::new();
        if let Some(items) = self.list(fields, "terms", at) {
            for (index, item) in items.iter().enumerate() {
                let at = format!("{at}.terms[{index}]");
                if let Some(term) = self.term(item, &at) {
                    terms.push(term);
                }
            }
        }
        let constant = constant?;
        if !terms.is_empty() && constant != Rational::ZERO && unit.as_deref() != Some("mm") {
            self.reader.refuse(
                "profile_constraint_units",
                &unit_at,
                "a nonzero constant added to a profile length must be in mm".to_owned(),
            );
        }
        Some(Linear {
            terms,
            constant,
            unit,
        })
    }

    fn term(&mut self, value: &Value, at: &str) -> Option<(Rational, String)> {
        let fields = self
            .reader
            .fields(value, at, &["coefficient", "parameter"])?;
        let parameter = self.scalar(fields, "parameter", at);
        let field = format!("{at}.coefficient");
        let coefficient = self
            .reader
            .required(fields, "coefficient", &field)
            .and_then(|value| self.exact(value, &field));
        let parameter = parameter?;
        if parameter.kind != Kind::F32 {
            self.reader.refuse(
                "profile_constraint_type",
                &format!("{at}.parameter"),
                "a linear term needs a numeric parameter".to_owned(),
            );
        }
        Some((coefficient?, parameter.name.clone()))
    }
}

fn linear_unit(linear: &Linear) -> Option<&str> {
    if !linear.terms.is_empty() {
        Some("mm")
    } else if linear.constant != Rational::ZERO {
        Some(linear.unit.as_deref().unwrap_or(""))
    } else {
        None
    }
}

const COMPARISONS: [(&str, Comparison); 6] = [
    ("eq", Comparison::Equal),
    ("ne", Comparison::NotEqual),
    ("lt", Comparison::Less),
    ("le", Comparison::AtMost),
    ("gt", Comparison::Greater),
    ("ge", Comparison::AtLeast),
];

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(name, value)| entry(name, value))
            .collect(),
    )
}

pub(super) fn to_value(rule: &Rule) -> Value {
    let scope = match &rule.scope {
        Scope::Profile => text("profile"),
        Scope::Artifact(target) => object([("artifact", text(target))]),
    };
    let status = match rule.status {
        Status::Hard => "hard",
        Status::Soft => "soft",
    };
    object([
        ("ast_version", Value::Int(i64::from(AST_VERSION))),
        ("id", text(&rule.id)),
        ("scope", scope),
        ("status", text(status)),
        ("provenance", texts_value(&rule.provenance)),
        (
            "template",
            Value::List(rule.template.iter().map(template_value).collect()),
        ),
        ("condition", expression_value(&rule.condition)),
    ])
}

fn template_value(part: &TemplatePart) -> Value {
    let (key, value) = match part {
        TemplatePart::Text(text) => ("text", text),
        TemplatePart::Label(name) => ("label", name),
        TemplatePart::ValueOf(name) => ("value_of", name),
    };
    object([(key, text(value))])
}

fn operand_value(operand: &Operand) -> Value {
    match operand {
        Operand::Bool(value) => Value::Bool(*value),
        Operand::Symbol(token) => text(token),
        Operand::Number(value) => exact_value(*value),
    }
}

fn expression_value(expression: &Expr) -> Value {
    match expression {
        Expr::Is(name, value) => object([
            ("op", text("is")),
            ("parameter", text(name)),
            ("value", operand_value(value)),
        ]),
        Expr::OneOf(name, values) => object([
            ("op", text("one_of")),
            ("parameter", text(name)),
            (
                "values",
                Value::List(values.iter().map(operand_value).collect()),
            ),
        ]),
        Expr::Same(left, right) => object([
            ("op", text("same")),
            ("left", text(left)),
            ("right", text(right)),
        ]),
        Expr::Compare(relation, left, right) => {
            let relation = match relation {
                Comparison::Equal => "eq",
                Comparison::NotEqual => "ne",
                Comparison::Less => "lt",
                Comparison::AtMost => "le",
                Comparison::Greater => "gt",
                Comparison::AtLeast => "ge",
            };
            object([
                ("op", text("compare")),
                ("relation", text(relation)),
                ("left", linear_value(left)),
                ("right", linear_value(right)),
            ])
        }
        Expr::Not(inner) => object([("op", text("not")), ("condition", expression_value(inner))]),
        Expr::All(items) | Expr::Any(items) => object([
            (
                "op",
                text(if matches!(expression, Expr::All(_)) {
                    "all"
                } else {
                    "any"
                }),
            ),
            (
                "conditions",
                Value::List(items.iter().map(expression_value).collect()),
            ),
        ]),
        Expr::Implies(premise, consequence) => object([
            ("op", text("implies")),
            ("if", expression_value(premise)),
            ("then", expression_value(consequence)),
        ]),
    }
}

fn exact_value(number: Rational) -> Value {
    if number.denominator() == 1 {
        if let Ok(whole) = i64::try_from(number.numerator()) {
            return Value::Int(whole);
        }
    }
    Value::Text(number.to_string())
}

fn linear_value(linear: &Linear) -> Value {
    let terms = Value::List(
        linear
            .terms
            .iter()
            .map(|(coefficient, name)| {
                object([
                    ("coefficient", exact_value(*coefficient)),
                    ("parameter", text(name)),
                ])
            })
            .collect(),
    );
    let mut fields = BTreeMap::from([
        entry("terms", terms),
        entry("constant", exact_value(linear.constant)),
    ]);
    if let Some(unit) = &linear.unit {
        fields.insert("unit".to_owned(), text(unit));
    }
    Value::Object(fields)
}
