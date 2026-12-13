//! Port of PowerDocu.Common/CharsetHelper.cs

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

const UNSAFE_CHARS: &[char] = &[':', '?', '<', '>', '/', '|', ',', '*', '&', '"', '#'];

/// Cleans a name so that it is safe for file and folder names:
/// strips diacritics (ä -> a), replaces non-ASCII and unsafe characters with '-',
/// collapses repeated dashes and trims dashes at both ends.
pub fn get_safe_name(s: &str) -> String {
    if s.is_empty() {
        return "NameNotDefined".to_string();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.nfd() {
        if is_combining_mark(c) {
            continue;
        }
        if (c as u32) > 127 || UNSAFE_CHARS.contains(&c) {
            out.push('-');
        } else {
            out.push(c);
        }
    }
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    out.trim_matches('-').to_string()
}

/// Port of HtmlBuilder.SanitizeAnchorId / CrossDocLinkHelper.SanitizeAnchorId
pub fn sanitize_anchor_id(name: &str) -> String {
    name.to_lowercase()
        .replace(' ', "-")
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_' || *c == '-')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_names() {
        assert_eq!(get_safe_name("Größe: Test/Flow"), "Gro-e- Test-Flow");
        assert_eq!(get_safe_name("Café"), "Cafe");
        assert_eq!(get_safe_name(""), "NameNotDefined");
        assert_eq!(get_safe_name("a -- b"), "a - b");
    }
    #[test]
    fn anchors() {
        assert_eq!(sanitize_anchor_id("Table-My Table (x)"), "table-my-table-x");
    }
}
