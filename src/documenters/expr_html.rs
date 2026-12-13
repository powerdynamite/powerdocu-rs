//! Expression helpers of MarkdownBuilder.cs and HtmlBuilder.cs
//! (AddExpressionDetails, AddExpressionTable, getCodeBlock / CodeBlock).
//! Both formats make HTML tables; `html` selects the HtmlBuilder variant
//! (CSS class, encoded text).

use crate::doc::html::encode;
use crate::entities::expression::{Expression, Operand};
use crate::entities::table::culture_cmp;

#[derive(Clone, Copy)]
pub struct ExprFmt {
    pub html: bool,
}

impl ExprFmt {
    pub fn table_start(&self) -> &'static str {
        if self.html {
            "<table class=\"expression-table\">"
        } else {
            "<table>"
        }
    }

    fn text(&self, s: &str) -> String {
        if self.html { encode(s) } else { s.to_string() }
    }

    /// getCodeBlock (Markdown) / CodeBlock (HTML)
    pub fn code(&self, code: &str) -> String {
        if self.html {
            if code.is_empty() {
                return String::new();
            }
            return format!("<code>{}</code>", encode(code));
        }
        if code.trim().is_empty() {
            return String::new();
        }
        if code.contains('\n') || code.contains('\r') {
            format!("<pre><code>{}</code></pre>", encode(code))
        } else {
            format!("<code>{}</code>", encode(code))
        }
    }

    /// AddExpressionDetails
    pub fn details(&self, inputs: &[Expression]) -> String {
        let mut t = String::from(self.table_start());
        for input in inputs {
            let mut cell = String::from("<td>");
            if input.operands.len() > 1 {
                cell.push_str(self.table_start());
                for op in &input.operands {
                    match op {
                        Operand::Expr(e) => cell.push_str(&self.table(e, false, false)),
                        o => {
                            cell.push_str("<tr><td>");
                            cell.push_str(&self.text(&o.display()));
                            cell.push_str("</td></tr>");
                        }
                    }
                }
                cell.push_str("</table></td>");
            } else {
                match input.operands.first() {
                    // PowerDocu adds one more "</table>" here, which closes the
                    // outer table too early. powerdocu-rs leaves it out.
                    Some(Operand::Expr(e)) => cell.push_str(&self.table(e, true, false)),
                    Some(Operand::Str(s)) => cell.push_str(&self.text(s)),
                    Some(Operand::List(l)) => {
                        cell.push_str(self.table_start());
                        cell.push_str(&self.list_rows(l));
                        cell.push_str("</table>");
                    }
                    None => {}
                }
                cell.push_str("</td>");
            }
            t.push_str("<tr><td>");
            t.push_str(&self.text(&input.operator));
            t.push_str("</td>");
            t.push_str(&cell);
            t.push_str("</tr>");
        }
        t.push_str("</table>");
        t
    }

    /// Rows for the expressions in a list operand (lists of expressions are
    /// flattened one level).
    pub fn list_rows(&self, list: &[Operand]) -> String {
        let mut o = String::new();
        for obj in list {
            match obj {
                Operand::Expr(e) => o.push_str(&self.table(e, false, false)),
                Operand::List(inner) => {
                    for x in inner {
                        if let Operand::Expr(e) = x {
                            o.push_str(&self.table(e, false, false));
                        }
                    }
                }
                Operand::Str(_) => {}
            }
        }
        o
    }

    /// AddExpressionTable
    pub fn table(&self, e: &Expression, new_table: bool, bold: bool) -> String {
        let mut t = if new_table {
            String::from(self.table_start())
        } else {
            String::new()
        };
        t.push_str("<tr><td>");
        if bold {
            t.push_str("<b>");
            t.push_str(&self.text(&e.operator));
            t.push_str("</b>");
        } else {
            t.push_str(&self.text(&e.operator));
        }
        t.push_str("</td><td>");
        if e.operands.len() > 1 {
            t.push_str(self.table_start());
            let mut sorted: Vec<&Operand> = e.operands.iter().collect();
            let keys: Vec<String> = sorted.iter().map(|o| sort_key(o)).collect();
            let mut idx: Vec<usize> = (0..sorted.len()).collect();
            idx.sort_by(|&a, &b| culture_cmp(&keys[a], &keys[b]));
            sorted = idx.into_iter().map(|i| &e.operands[i]).collect();
            for op in sorted {
                match op {
                    Operand::Str(s) => {
                        t.push_str("<tr><td>");
                        t.push_str(&self.code(s));
                        t.push_str("</td></tr>");
                    }
                    Operand::Expr(x) => t.push_str(&self.table(x, false, false)),
                    Operand::List(_) => t.push_str("<tr><td></td></tr>"),
                }
            }
            t.push_str("</table>");
        } else if let Some(first) = e.operands.first() {
            match first {
                Operand::Str(s) => t.push_str(&self.code(s)),
                Operand::List(l) => {
                    for obj in l {
                        match obj {
                            Operand::List(inner) => {
                                for x in inner {
                                    if let Operand::Expr(x) = x {
                                        t.push_str(&self.table(x, true, false));
                                    }
                                }
                            }
                            Operand::Expr(x) => t.push_str(&self.table(x, true, false)),
                            Operand::Str(s) => {
                                t.push_str(&self.text(s));
                                t.push_str("<br/>");
                            }
                        }
                    }
                }
                Operand::Expr(x) => t.push_str(&self.table(x, true, false)),
            }
        }
        t.push_str("</td></tr>");
        if new_table {
            t.push_str("</table>");
        }
        t
    }

    /// Value cell of one action input (FlowMarkdownBuilder / FlowHtmlBuilder addActionInfo).
    pub fn action_input_cell(&self, input: &Expression) -> String {
        let mut cell = String::new();
        if input.operands.len() > 1 {
            cell.push_str(self.table_start());
            for op in &input.operands {
                match op {
                    Operand::Expr(e) => cell.push_str(&self.table(e, false, false)),
                    o => {
                        cell.push_str("<tr><td>");
                        cell.push_str(&self.code(&o.display()));
                        cell.push_str("</td></tr>");
                    }
                }
            }
            cell.push_str("</table>");
        } else {
            match input.operands.first() {
                None => {
                    if !self.html {
                        cell.push_str("<tr><td></td></tr>");
                    }
                }
                Some(Operand::Expr(e)) => cell.push_str(&self.table(e, true, false)),
                Some(Operand::List(l)) => {
                    cell.push_str(self.table_start());
                    cell.push_str(&self.list_rows(l));
                    cell.push_str("</table>");
                }
                Some(Operand::Str(s)) => cell.push_str(&self.code(s)),
            }
        }
        cell
    }
}

/// object.ToString() of an operand as PowerDocu sorts by it.
pub(crate) fn sort_key(o: &Operand) -> String {
    match o {
        Operand::List(_) => "System.Collections.Generic.List`1[System.Object]".into(),
        o => o.display(),
    }
}
