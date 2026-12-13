//! Port of PowerDocu.Common/Expression.cs: a JSON property of a flow
//! definition as an operator with operands.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Str(String),
    Expr(Expression),
    List(Vec<Operand>),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Expression {
    pub operator: String,
    pub operands: Vec<Operand>,
}

/// JValue.ToString(): strings as they are, numbers and booleans in .NET format.
pub fn jvalue_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64().filter(|_| n.is_f64()) {
                if f.fract() == 0.0 && f.abs() < 1e15 {
                    format!("{}", f as i64)
                } else {
                    format!("{f}")
                }
            } else {
                n.to_string()
            }
        }
        // JToken.ToString() of a container is indented JSON.
        other => serde_json::to_string_pretty(other).unwrap_or_default(),
    }
}

/// int.TryParse (invariant): optional white space and sign, 32-bit range.
pub fn try_parse_int(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (neg, digits) = match t.as_bytes()[0] {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let v: i64 = digits.parse().ok()?;
    let v = if neg { -v } else { v };
    i32::try_from(v).ok()
}

fn push_scalar(sb: &mut String, s: &str) {
    match try_parse_int(s) {
        Some(i) => sb.push_str(&i.to_string()),
        None => {
            sb.push('"');
            sb.push_str(s);
            sb.push('"');
        }
    }
}

impl Operand {
    /// object.ToString() as C# gives it for the operand.
    pub fn display(&self) -> String {
        match self {
            Operand::Str(s) => s.clone(),
            Operand::Expr(e) => e.to_string(),
            Operand::List(l) => list_to_string(l),
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Operand::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_expr(&self) -> Option<&Expression> {
        match self {
            Operand::Expr(e) => Some(e),
            _ => None,
        }
    }
}

impl std::fmt::Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut sb = String::new();
        sb.push('"');
        sb.push_str(&self.operator);
        sb.push_str("\": ");
        let many = self.operands.len() > 1;
        if many {
            sb.push('{');
        }
        for (i, op) in self.operands.iter().enumerate() {
            match op {
                Operand::List(l) => sb.push_str(&list_to_string(l)),
                Operand::Expr(e) => sb.push_str(&e.to_string()),
                Operand::Str(s) => push_scalar(&mut sb, s),
            }
            if many && i + 1 != self.operands.len() {
                sb.push_str(", ");
            }
        }
        if many {
            sb.push('}');
        }
        f.write_str(&sb)
    }
}

impl Expression {
    pub fn new(operator: impl Into<String>) -> Self {
        Expression {
            operator: operator.into(),
            operands: Vec::new(),
        }
    }

    /// Expression.parseExpressions(JProperty)
    pub fn parse(name: &str, value: &Value) -> Expression {
        let mut e = Expression::new(name);
        match value {
            Value::Array(items) => {
                let mut list = Vec::new();
                for item in items {
                    match item {
                        Value::Object(m) => {
                            list.push(Operand::List(
                                m.iter()
                                    .map(|(k, v)| Operand::Expr(Expression::parse(k, v)))
                                    .collect(),
                            ));
                        }
                        Value::Array(_) => {}
                        v => list.push(Operand::Str(jvalue_to_string(v))),
                    }
                }
                e.operands.push(Operand::List(list));
            }
            Value::Object(m) => {
                for (k, v) in m {
                    e.operands.push(Operand::Expr(Expression::parse(k, v)));
                }
            }
            v => e.operands.push(Operand::Str(jvalue_to_string(v))),
        }
        e
    }

    pub fn child(&self, operator: &str) -> Option<&Expression> {
        self.operands.iter().find_map(|o| match o {
            Operand::Expr(e) if e.operator.eq_ignore_ascii_case(operator) => Some(e),
            _ => None,
        })
    }

    /// FindExpressionStringValue
    pub fn child_str(&self, operator: &str) -> Option<&str> {
        self.child(operator)
            .and_then(|e| e.operands.first())
            .and_then(Operand::as_str)
    }
}

/// Expression.createStringFromExpressionList
pub fn list_to_string(operands: &[Operand]) -> String {
    let mut sb = String::from("[");
    let n = operands.len();
    for (i, op) in operands.iter().enumerate() {
        match op {
            Operand::List(inner) => {
                sb.push('{');
                let m = inner.len();
                for (j, o) in inner.iter().enumerate() {
                    if let Operand::Expr(e) = o {
                        sb.push_str(&e.to_string());
                    }
                    if m > 1 && j + 1 != m {
                        sb.push_str(", ");
                    }
                }
                sb.push('}');
            }
            Operand::Str(s) => push_scalar(&mut sb, s),
            Operand::Expr(_) => {}
        }
        if n > 1 && i + 1 != n {
            sb.push_str(", ");
        }
    }
    sb.push(']');
    json_prettify(&sb)
}

/// JsonUtil.JsonPrettify: indented JSON if the text is valid JSON, else as is.
pub fn json_prettify(json: &str) -> String {
    if json.trim().is_empty() {
        return json.to_string();
    }
    match serde_json::from_str::<Value>(json) {
        Ok(v) => serde_json::to_string_pretty(&v).unwrap_or_else(|_| json.to_string()),
        Err(_) => json.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn to_string_matches_powerdocu() {
        let e = Expression::parse("and", &json!({"equals": ["@a", 5], "not": {"x": "y"}}));
        assert_eq!(
            e.to_string(),
            "\"and\": {\"equals\": [\n  \"@a\",\n  5\n], \"not\": \"x\": \"y\"}"
        );
        assert_eq!(try_parse_int(" 7 "), Some(7));
        assert_eq!(try_parse_int("1.5"), None);
        assert_eq!(jvalue_to_string(&json!(true)), "True");
        assert_eq!(jvalue_to_string(&json!(2.0)), "2");
    }
}
