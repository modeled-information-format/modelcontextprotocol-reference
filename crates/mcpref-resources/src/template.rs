//! Templates such as `guides/{topic}.md`, which stand for several files.

use std::collections::BTreeSet;

use crate::uri;

/// A part of a template.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    /// Text that has to be there, as it is in a URI.
    Text(String),
    /// A name in braces. It stands for one or more characters, but never for a `/`.
    Name,
}

/// A template that was checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// The template as clients see it, in the form of RFC 6570.
    pub uri: String,
    parts: Vec<Part>,
}

impl Template {
    /// Reads a template that is written as a path.
    pub fn parse(path: &str) -> Result<Self, &'static str> {
        const BRACES: &str = "a brace has no partner";
        let mut parts = Vec::new();
        let mut names = BTreeSet::new();
        let mut shown = String::new();
        let mut rest = path;
        while let Some((text, after)) = rest.split_once('{') {
            let (name, after) = after.split_once('}').ok_or(BRACES)?;
            let good = |c: char| c.is_ascii_alphanumeric() || c == '_';
            if name.is_empty() || !name.chars().all(good) {
                return Err("a name in braces needs letters, digits, and '_' only");
            }
            if !names.insert(name) {
                return Err("a name in braces is used twice");
            }
            parts.push(literal(text)?);
            parts.push(Part::Name);
            shown.extend([&uri::encode(text), "{", name, "}"]);
            rest = after;
        }
        if names.is_empty() {
            return Err("it has no name in braces, such as {topic}");
        }
        parts.push(literal(rest)?);
        shown.push_str(&uri::encode(rest));
        Ok(Self {
            uri: format!("{}{shown}", uri::of("")),
            parts,
        })
    }

    /// Whether the template stands for a file.
    pub fn covers(&self, path: &str) -> bool {
        fits(&self.parts, &uri::encode(path))
    }
}

fn literal(text: &str) -> Result<Part, &'static str> {
    if text.contains('}') {
        return Err("a brace has no partner");
    }
    Ok(Part::Text(uri::encode(text)))
}

fn fits(parts: &[Part], uri: &str) -> bool {
    match parts.split_first() {
        None => uri.is_empty(),
        Some((Part::Text(text), after)) => uri
            .strip_prefix(text.as_str())
            .is_some_and(|rest| fits(after, rest)),
        Some((Part::Name, after)) => {
            let end = uri.find('/').unwrap_or(uri.len());
            // The encoded URI is ASCII, so every place in it can be split.
            (1..=end).any(|at| fits(after, &uri[at..]))
        },
    }
}
