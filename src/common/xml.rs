//! Small helpers that give roxmltree an API close to the
//! System.Xml calls (SelectSingleNode, Attributes, InnerText) that PowerDocu uses.
//!
//! Documents are leaked (`'static`) on purpose: a CLI run documents a few
//! solutions and exits, and static nodes let the entity types keep a node
//! like the C# classes keep an XmlNode.

use anyhow::Result;
use roxmltree::{Document, Node};

pub type XNode = Node<'static, 'static>;

pub fn parse(text: String) -> Result<&'static Document<'static>> {
    let text: &'static str = Box::leak(
        text.trim_start_matches('\u{feff}')
            .to_string()
            .into_boxed_str(),
    );
    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = Document::parse_with_options(text, opts)?;
    Ok(Box::leak(Box::new(doc)))
}

pub trait NodeExt: Sized {
    /// First child element with this name (case-sensitive, like XPath).
    fn child(&self, name: &str) -> Option<Self>;
    /// Follow a relative path "a/b/c". The first matching element at each step.
    fn select(&self, path: &str) -> Option<Self>;
    /// All elements that match the path "a/b/c" (like SelectNodes).
    fn select_all(&self, path: &str) -> Vec<Self>;
    /// Child elements with this name.
    fn children_named(&self, name: &str) -> Vec<Self>;
    /// Child elements.
    fn elements(&self) -> Vec<Self>;
    /// Attribute value, if present.
    fn attr(&self, name: &str) -> Option<String>;
    /// InnerText: all descendant text joined.
    fn inner_text(&self) -> String;
    /// InnerText of the node at path, if the node exists.
    fn text_at(&self, path: &str) -> Option<String>;
    /// InnerText of the node at path, or "".
    fn text_or_empty(&self, path: &str) -> String {
        self.text_at(path).unwrap_or_default()
    }
    /// `SelectSingleNode(path)?.InnerText.Equals("1") ?? false`
    fn is_one(&self, path: &str) -> bool {
        self.text_at(path).as_deref() == Some("1")
    }
    /// Attribute of the node at path.
    fn attr_at(&self, path: &str, attr: &str) -> Option<String>;
    /// Element name.
    fn name(&self) -> &str;
    fn parent_element(&self) -> Option<Self>;
}

impl NodeExt for XNode {
    fn child(&self, name: &str) -> Option<Self> {
        self.children()
            .find(|c| c.is_element() && c.tag_name().name() == name)
    }

    fn select(&self, path: &str) -> Option<Self> {
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        fn walk(n: XNode, parts: &[&str]) -> Option<XNode> {
            let Some((first, rest)) = parts.split_first() else {
                return Some(n);
            };
            for c in n
                .children()
                .filter(|c| c.is_element() && c.tag_name().name() == *first)
            {
                if let Some(found) = walk(c, rest) {
                    return Some(found);
                }
            }
            None
        }
        walk(*self, &parts)
    }

    fn select_all(&self, path: &str) -> Vec<Self> {
        let mut current = vec![*self];
        for part in path.split('/').filter(|p| !p.is_empty()) {
            let mut next = Vec::new();
            for n in current {
                next.extend(
                    n.children()
                        .filter(|c| c.is_element() && c.tag_name().name() == part),
                );
            }
            current = next;
        }
        current
    }

    fn children_named(&self, name: &str) -> Vec<Self> {
        self.children()
            .filter(|c| c.is_element() && c.tag_name().name() == name)
            .collect()
    }

    fn elements(&self) -> Vec<Self> {
        self.children().filter(|c| c.is_element()).collect()
    }

    fn attr(&self, name: &str) -> Option<String> {
        self.attributes()
            .find(|a| a.name() == name)
            .map(|a| a.value().to_string())
    }

    fn inner_text(&self) -> String {
        let mut s = String::new();
        for d in self.descendants() {
            if d.is_text() {
                s.push_str(d.text().unwrap_or(""));
            }
        }
        s
    }

    fn text_at(&self, path: &str) -> Option<String> {
        self.select(path).map(|n| n.inner_text())
    }

    fn attr_at(&self, path: &str, attr: &str) -> Option<String> {
        self.select(path).and_then(|n| n.attr(attr))
    }

    fn name(&self) -> &str {
        self.tag_name().name()
    }

    fn parent_element(&self) -> Option<Self> {
        self.parent().filter(|p| p.is_element())
    }
}

/// Read the `description` attributes of child elements keyed by `languagecode`,
/// in document order (like the C# Dictionary filled in a loop).
pub fn localized_map(node: Option<XNode>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if let Some(n) = node {
        for c in n.elements() {
            if let (Some(l), Some(d)) = (c.attr("languagecode"), c.attr("description"))
                && !out.iter().any(|(k, _)| *k == l)
            {
                out.push((l, d));
            }
        }
    }
    out
}
