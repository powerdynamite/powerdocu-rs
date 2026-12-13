//! A small YAML node model that acts like YamlDotNet's representation model
//! (YamlMappingNode, YamlSequenceNode, YamlScalarNode), which PowerDocu uses
//! to read Copilot Studio topics. Scalars keep their text as it is (no type
//! conversion), mappings keep the key order, and `to_string` gives the same
//! text as YamlDotNet's `ToString()`.

use std::collections::HashMap;
use std::fmt;

use regex::Regex;
use std::sync::LazyLock;
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::{Marker, TScalarStyle};

#[derive(Clone, Debug)]
pub enum Y {
    Scalar(String),
    Seq(Vec<Y>),
    Map(Vec<(Y, Y)>),
}

impl Y {
    /// `mapping.Children.TryGetValue(new YamlScalarNode(key))`
    pub fn get(&self, key: &str) -> Option<&Y> {
        match self {
            Y::Map(m) => m
                .iter()
                .find(|(k, _)| matches!(k, Y::Scalar(s) if s == key))
                .map(|(_, v)| v),
            _ => None,
        }
    }
    /// `get(key)?.ToString()`
    pub fn s(&self, key: &str) -> Option<String> {
        self.get(key).map(|v| v.to_string())
    }
    /// `get(key)?.ToString() ?? ""`
    pub fn se(&self, key: &str) -> String {
        self.s(key).unwrap_or_default()
    }
    pub fn as_map(&self) -> Option<&[(Y, Y)]> {
        match self {
            Y::Map(m) => Some(m),
            _ => None,
        }
    }
    pub fn as_seq(&self) -> Option<&[Y]> {
        match self {
            Y::Seq(s) => Some(s),
            _ => None,
        }
    }
    pub fn is_map(&self) -> bool {
        matches!(self, Y::Map(_))
    }
    /// A mapping child: `get(key) is YamlMappingNode`.
    pub fn map(&self, key: &str) -> Option<&Y> {
        self.get(key).filter(|v| v.is_map())
    }
    pub fn seq(&self, key: &str) -> Option<&[Y]> {
        self.get(key).and_then(Y::as_seq)
    }
}

/// YamlDotNet's ToString(): scalars as their value, sequences as
/// `[ a, b ]` and mappings as `{ { key, value }, { key, value } }`.
impl fmt::Display for Y {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Y::Scalar(s) => f.write_str(s),
            Y::Seq(items) => {
                f.write_str("[ ")?;
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{it}")?;
                }
                f.write_str(" ]")
            }
            Y::Map(m) => {
                f.write_str("{ ")?;
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{{ {k}, {v} }}")?;
                }
                f.write_str(" }")
            }
        }
    }
}

enum Frame {
    Seq(Vec<Y>, usize),
    Map(Vec<(Y, Y)>, Option<Y>, usize),
}

#[derive(Default)]
struct Builder {
    stack: Vec<Frame>,
    docs: Vec<Y>,
    anchors: HashMap<usize, Y>,
    error: bool,
}

impl Builder {
    fn push_value(&mut self, v: Y, anchor: usize) {
        if anchor > 0 {
            self.anchors.insert(anchor, v.clone());
        }
        match self.stack.last_mut() {
            None => self.docs.push(v),
            Some(Frame::Seq(items, _)) => items.push(v),
            Some(Frame::Map(m, key, _)) => match key.take() {
                None => *key = Some(v),
                Some(k) => {
                    // YamlDotNet refuses duplicate keys.
                    if m.iter().any(|(e, _)| same_key(e, &k)) {
                        self.error = true;
                    }
                    m.push((k, v));
                }
            },
        }
    }
}

fn same_key(a: &Y, b: &Y) -> bool {
    match (a, b) {
        (Y::Scalar(x), Y::Scalar(y)) => x == y,
        _ => false,
    }
}

impl MarkedEventReceiver for Builder {
    fn on_event(&mut self, ev: Event, _mark: Marker) {
        match ev {
            Event::Scalar(value, style, anchor, _) => {
                // An empty plain value: YamlDotNet gives "".
                let value = if style == TScalarStyle::Plain && value == "~" {
                    String::new()
                } else {
                    value
                };
                self.push_value(Y::Scalar(value), anchor);
            }
            Event::SequenceStart(anchor, _) => self.stack.push(Frame::Seq(Vec::new(), anchor)),
            Event::MappingStart(anchor, _) => self.stack.push(Frame::Map(Vec::new(), None, anchor)),
            Event::SequenceEnd | Event::MappingEnd => match self.stack.pop() {
                Some(Frame::Seq(items, a)) => self.push_value(Y::Seq(items), a),
                Some(Frame::Map(m, _, a)) => self.push_value(Y::Map(m), a),
                None => self.error = true,
            },
            Event::Alias(id) => {
                let v = self.anchors.get(&id).cloned();
                match v {
                    Some(v) => self.push_value(v, 0),
                    None => self.error = true,
                }
            }
            _ => {}
        }
    }
}

/// Load the first document. `None` when the text is not valid YAML
/// (YamlDotNet throws, and PowerDocu catches the exception).
pub fn load(text: &str) -> Option<Y> {
    let mut b = Builder::default();
    let mut p = Parser::new_from_str(text);
    p.load(&mut b, true).ok()?;
    if b.error {
        return None;
    }
    b.docs.into_iter().next()
}

static BLOCK_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*(?:-\s+)?)[\w][\w._-]*:\s+[|>][-+]?\s*$").unwrap());
static AT_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)([\w._-]*@[\w.@_-]*)(\s*:)").unwrap());
static PLAIN_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*(?:-\s+)?[\w][\w._-]*:\s)(.+)$").unwrap());

/// BotComponent.SanitizeYaml: quote keys with '@' and plain values that
/// YAML cannot read (values with ": " or a first indicator character),
/// but not inside block scalars.
pub fn sanitize(yaml: &str) -> String {
    let mut result: Vec<String> = Vec::new();
    let mut block_indent: i64 = -1;
    for line in yaml.split('\n') {
        let trimmed = line.trim_end_matches('\r');
        if block_indent >= 0 {
            if trimmed.trim().is_empty() {
                result.push(line.to_string());
                continue;
            }
            let indent = (trimmed.len() - trimmed.trim_start().len()) as i64;
            if indent > block_indent {
                result.push(line.to_string());
                continue;
            }
            block_indent = -1;
        }
        if BLOCK_START.is_match(trimmed) {
            block_indent = (trimmed.len() - trimmed.trim_start().len()) as i64;
            result.push(line.to_string());
            continue;
        }
        let s = AT_KEY.replace(trimmed, "$1\"$2\"$3").to_string();
        let s = match PLAIN_VALUE.captures(&s) {
            Some(c) => {
                let prefix = c.get(1).unwrap().as_str();
                let value = c.get(2).unwrap().as_str();
                let first = value.chars().next();
                if matches!(first, Some('"' | '\'' | '|' | '>' | '[' | '{')) {
                    s.clone()
                } else {
                    let needs =
                        first.is_some_and(|f| "*&!#%@`".contains(f)) || value.contains(": ");
                    if needs {
                        format!(
                            "{prefix}\"{}\"",
                            value.replace('\\', "\\\\").replace('"', "\\\"")
                        )
                    } else {
                        s.clone()
                    }
                }
            }
            None => s,
        };
        result.push(s);
    }
    result.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_and_prints_like_yamldotnet() {
        let y = load("kind: A\nlist:\n  - a\n  - b\nmap:\n  x: 1\n  y: \"007\"\nempty:\n").unwrap();
        assert_eq!(y.se("kind"), "A");
        assert_eq!(y.se("list"), "[ a, b ]");
        assert_eq!(y.se("map"), "{ { x, 1 }, { y, 007 } }");
        assert_eq!(y.se("empty"), "");
        assert!(load("a: 1\na: 2\n").is_none());
    }

    #[test]
    fn sanitizes_values() {
        let s = sanitize("kind: X\nactivity: Note: this\nuser@x.com: 1\ntext: |-\n  a: b\n");
        assert_eq!(
            s,
            "kind: X\nactivity: \"Note: this\"\n\"user@x.com\": 1\ntext: |-\n  a: b\n"
        );
        let y = load(&s).unwrap();
        assert_eq!(y.se("activity"), "Note: this");
        assert_eq!(y.se("text"), "a: b");
    }
}
