//! A small Power Fx lexer and call scanner. PowerDocu uses the Power Fx engine
//! (Microsoft.PowerFx) for two things only: the identifiers of a formula
//! (Engine.Tokenize, TokKind.Ident) and the calls of Set, UpdateContext,
//! Navigate, Collect and ClearCollect (a TexlVisitor). This module does the
//! same on the formula text.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    /// Punctuation or operator.
    Sym(char),
    /// Strings, numbers, keywords, and other tokens.
    Other,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub start: usize,
    pub end: usize,
}

type Call = (usize, String, Vec<(usize, usize)>);

const KEYWORDS: &[&str] = &[
    "true", "false", "And", "Or", "Not", "in", "exactin", "Self", "Parent", "As",
];

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}
fn is_ident_part(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

struct Lexer<'a> {
    chars: Vec<(usize, char)>,
    src: &'a str,
    i: usize,
    out: Vec<Token>,
}

impl Lexer<'_> {
    fn peek(&self, k: usize) -> Option<char> {
        self.chars.get(self.i + k).map(|c| c.1)
    }
    fn pos(&self) -> usize {
        self.chars
            .get(self.i)
            .map(|c| c.0)
            .unwrap_or(self.src.len())
    }

    /// Lex until the end, or until a '}' at depth 0 when `in_island` (string interpolation).
    fn run(&mut self, in_island: bool) {
        let mut depth = 0i32;
        while let Some(c) = self.peek(0) {
            let start = self.pos();
            if c.is_whitespace() {
                self.i += 1;
            } else if c == '/' && self.peek(1) == Some('/') {
                while let Some(c) = self.peek(0) {
                    if c == '\n' {
                        break;
                    }
                    self.i += 1;
                }
            } else if c == '/' && self.peek(1) == Some('*') {
                self.i += 2;
                while self.peek(0).is_some()
                    && !(self.peek(0) == Some('*') && self.peek(1) == Some('/'))
                {
                    self.i += 1;
                }
                self.i = (self.i + 2).min(self.chars.len());
            } else if c == '$' && self.peek(1) == Some('"') {
                self.i += 2;
                self.interpolated();
                self.push(Tok::Other, start);
            } else if c == '"' {
                self.i += 1;
                while let Some(c) = self.peek(0) {
                    self.i += 1;
                    if c == '"' {
                        if self.peek(0) == Some('"') {
                            self.i += 1;
                        } else {
                            break;
                        }
                    }
                }
                self.push(Tok::Other, start);
            } else if c == '\'' {
                self.i += 1;
                let mut name = String::new();
                while let Some(c) = self.peek(0) {
                    self.i += 1;
                    if c == '\'' {
                        if self.peek(0) == Some('\'') {
                            self.i += 1;
                            name.push('\'');
                        } else {
                            break;
                        }
                    } else {
                        name.push(c);
                    }
                }
                self.push(Tok::Ident(name), start);
            } else if c.is_ascii_digit()
                || (c == '.' && self.peek(1).is_some_and(|d| d.is_ascii_digit()))
            {
                while let Some(c) = self.peek(0) {
                    if c.is_ascii_digit() || c == '.' {
                        self.i += 1;
                    } else if (c == 'e' || c == 'E')
                        && self
                            .peek(1)
                            .is_some_and(|d| d.is_ascii_digit() || d == '-' || d == '+')
                    {
                        self.i += 2;
                    } else {
                        break;
                    }
                }
                self.push(Tok::Other, start);
            } else if is_ident_start(c) {
                let mut name = String::new();
                while let Some(c) = self.peek(0) {
                    if is_ident_part(c) {
                        name.push(c);
                        self.i += 1;
                    } else {
                        break;
                    }
                }
                if KEYWORDS.contains(&name.as_str()) {
                    self.push(Tok::Other, start);
                } else {
                    self.push(Tok::Ident(name), start);
                }
            } else {
                if in_island {
                    if c == '{' {
                        depth += 1;
                    } else if c == '}' {
                        if depth == 0 {
                            self.i += 1;
                            return;
                        }
                        depth -= 1;
                    }
                }
                self.i += 1;
                self.push(Tok::Sym(c), start);
            }
        }
    }

    /// The rest of $"...": text, {{ and }} escapes, "" quotes, and {expression} islands.
    fn interpolated(&mut self) {
        while let Some(c) = self.peek(0) {
            match c {
                '"' if self.peek(1) == Some('"') => self.i += 2,
                '"' => {
                    self.i += 1;
                    return;
                }
                '{' if self.peek(1) == Some('{') => self.i += 2,
                '}' if self.peek(1) == Some('}') => self.i += 2,
                '{' => {
                    self.i += 1;
                    self.run(true);
                }
                _ => self.i += 1,
            }
        }
    }

    fn push(&mut self, tok: Tok, start: usize) {
        let end = self.pos();
        self.out.push(Token { tok, start, end });
    }
}

pub fn tokenize(src: &str) -> Vec<Token> {
    let mut l = Lexer {
        chars: src.char_indices().collect(),
        src,
        i: 0,
        out: Vec::new(),
    };
    l.run(false);
    l.out
}

/// Identifiers of a formula (GetIdentifiers).
pub fn identifiers(src: &str) -> Vec<String> {
    let mut seen = Vec::new();
    for t in tokenize(src) {
        if let Tok::Ident(n) = t.tok
            && !seen.contains(&n)
        {
            seen.push(n);
        }
    }
    seen
}

/// What FormulaVisitor collects from a formula.
#[derive(Debug, Default, PartialEq)]
pub struct FormulaInfo {
    pub global_variables: Vec<String>,
    pub context_variables: Vec<String>,
    pub collections: Vec<String>,
    pub navigation_targets: Vec<String>,
}

fn is_sym(t: &Token, c: char) -> bool {
    t.tok == Tok::Sym(c)
}

/// A single unqualified name (FirstNameNode).
fn first_name(arg: &[Token]) -> Option<String> {
    match arg {
        [
            Token {
                tok: Tok::Ident(n), ..
            },
        ] => Some(n.clone()),
        _ => None,
    }
}

/// The field names of a record literal (RecordNode.Ids).
fn record_ids(arg: &[Token]) -> Option<Vec<String>> {
    if arg.len() < 2 || !is_sym(&arg[0], '{') || !is_sym(arg.last().unwrap(), '}') {
        return None;
    }
    let inner = &arg[1..arg.len() - 1];
    let mut ids = Vec::new();
    let mut depth = 0;
    for (i, t) in inner.iter().enumerate() {
        match t.tok {
            Tok::Sym('(' | '[' | '{') => depth += 1,
            Tok::Sym(')' | ']' | '}') => depth -= 1,
            Tok::Ident(ref n) if depth == 0 && inner.get(i + 1).is_some_and(|x| is_sym(x, ':')) => {
                ids.push(n.clone());
            }
            _ => {}
        }
    }
    Some(ids)
}

/// Find all calls and collect what PowerDocu's FormulaVisitor collects.
/// Calls are visited inner first (PostVisit), as in Power Fx.
pub fn analyze(src: &str) -> FormulaInfo {
    let toks = tokenize(src);
    // (end index, head, arg ranges)
    let mut calls: Vec<Call> = Vec::new();
    for i in 0..toks.len() {
        let Tok::Ident(head) = &toks[i].tok else {
            continue;
        };
        if !toks.get(i + 1).is_some_and(|t| is_sym(t, '(')) {
            continue;
        }
        let mut args = Vec::new();
        let mut depth = 0;
        let mut arg_start = i + 2;
        let mut j = i + 2;
        let mut closed = false;
        while j < toks.len() {
            match toks[j].tok {
                Tok::Sym('(' | '[' | '{') => depth += 1,
                Tok::Sym(')') if depth == 0 => {
                    if j > arg_start || !args.is_empty() {
                        args.push((arg_start, j));
                    }
                    closed = true;
                    break;
                }
                Tok::Sym(')' | ']' | '}') => depth -= 1,
                Tok::Sym(',' | ';') if depth == 0 => {
                    args.push((arg_start, j));
                    arg_start = j + 1;
                }
                _ => {}
            }
            j += 1;
        }
        if !closed && j > arg_start {
            args.push((arg_start, j.min(toks.len())));
        }
        calls.push((j, head.clone(), args));
    }
    // PostVisit order: a call is finished when its closing parenthesis is reached.
    calls.sort_by_key(|c| c.0);
    let mut info = FormulaInfo::default();
    for (_, head, args) in calls {
        let arg = |k: usize| args.get(k).map(|&(a, b)| &toks[a..b]);
        match head.as_str() {
            "Set" => {
                if let Some(n) = arg(0).and_then(first_name) {
                    info.global_variables.push(n);
                }
            }
            "UpdateContext" => {
                if let Some(ids) = arg(0).and_then(record_ids) {
                    info.context_variables.extend(ids);
                }
            }
            "Navigate" => {
                if let Some(a0) = arg(0).filter(|a| !a.is_empty()) {
                    let target = first_name(a0).unwrap_or_else(|| {
                        src[a0[0].start..a0[a0.len() - 1].end].trim().to_string()
                    });
                    info.navigation_targets.push(target);
                }
                if args.len() >= 3
                    && let Some(ids) = arg(2).and_then(record_ids)
                {
                    info.context_variables.extend(ids);
                }
            }
            "Collect" | "ClearCollect" => {
                if let Some(n) = arg(0).and_then(first_name) {
                    info.collections.push(n);
                }
            }
            _ => {}
        }
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_variables_and_navigation() {
        let f = r#"Set(gblUser, User()); UpdateContext({locShow: true, 'loc Two': 1});
            ClearCollect(colItems, Filter(Items, Status = "Open // not a comment"));
            Navigate(scrDetails, ScreenTransition.Fade, {ctxId: ThisItem.ID}) // comment Set(x,1)
            /* Set(y, 2) */ Notify($"Hello {Set(gblInner, 3)} ""x""")"#;
        let i = analyze(f);
        assert_eq!(i.global_variables, vec!["gblUser", "gblInner"]);
        assert_eq!(i.context_variables, vec!["locShow", "loc Two", "ctxId"]);
        assert_eq!(i.collections, vec!["colItems"]);
        assert_eq!(i.navigation_targets, vec!["scrDetails"]);
        let ids = identifiers(f);
        assert!(ids.contains(&"gblUser".to_string()));
        assert!(ids.contains(&"Status".to_string()));
        assert!(!ids.contains(&"true".to_string()));
        assert!(!ids.contains(&"y".to_string()));
    }

    #[test]
    fn navigate_with_expression() {
        let i = analyze("Navigate(If(x, Screen1, Screen2))");
        assert_eq!(i.navigation_targets, vec!["If(x, Screen1, Screen2)"]);
    }
}
