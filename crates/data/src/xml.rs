//! A small XML reader for the install's animation and action group files: elements, attributes and text, with
//! comments, the declaration and processing instructions skipped. It never panics; malformed text is an error.

use std::fmt;

/// An element: its tag, attributes in order, child elements and the text directly inside it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Element {
    pub tag: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Element>,
    /// The text directly inside the element (all text pieces joined), entities decoded.
    pub text: String,
}

impl Element {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// The first child element of a tag.
    pub fn child(&self, tag: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.tag == tag)
    }
}

/// Why a text is not well-formed enough to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlError {
    pub at: usize,
    pub reason: String,
}

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "XML error at byte {}: {}", self.at, self.reason)
    }
}

impl std::error::Error for XmlError {}

/// A byte order mark a document may start with (part of the XML standard, not content).
const BYTE_ORDER_MARK: char = '\u{feff}';

/// The deepest element nesting read. Real files nest a dozen levels; the limit keeps hostile input from
/// overflowing the stack (the reader recurses once per level).
const MOST_NESTING_DEPTH: usize = 512;

/// The longest entity or character reference looked for after an ampersand (`&#x10FFFF;` is 10 bytes), so a long
/// run of ampersands is read in linear time.
const MOST_REFERENCE_BYTES: usize = 16;

/// Reads a document's root element.
pub fn parse_xml(text: &str) -> Result<Element, XmlError> {
    let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    let mut parser = Parser {
        text,
        at: 0,
        depth: 0,
    };
    parser.skip_misc();
    let root = parser.element()?;
    parser.skip_misc();
    if parser.at < text.len() {
        return Err(parser.error("text after the root element"));
    }
    Ok(root)
}

struct Parser<'t> {
    text: &'t str,
    at: usize,
    /// Elements currently open.
    depth: usize,
}

impl<'t> Parser<'t> {
    fn error(&self, reason: &str) -> XmlError {
        XmlError {
            at: self.at,
            reason: reason.to_owned(),
        }
    }

    fn rest(&self) -> &'t str {
        &self.text[self.at..]
    }

    fn skip_whitespace(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start().len();
    }

    /// White space, comments, the declaration, processing instructions and a document type.
    fn skip_misc(&mut self) {
        loop {
            self.skip_whitespace();
            let skipped = self.skip_between("<!--", "-->")
                || self.skip_between("<?", "?>")
                || self.skip_between("<!DOCTYPE", ">");
            if !skipped {
                return;
            }
        }
    }

    /// Skips `open ... close` when the text continues with `open`; an unclosed one runs to the end.
    fn skip_between(&mut self, open: &str, close: &str) -> bool {
        if !self.rest().starts_with(open) {
            return false;
        }
        let after = self.at + open.len();
        self.at = self.text[after..]
            .find(close)
            .map_or(self.text.len(), |i| after + i + close.len());
        true
    }

    fn name(&mut self) -> Result<String, XmlError> {
        let rest = self.rest();
        let end = rest
            .find(|c: char| c.is_whitespace() || "/>=".contains(c))
            .unwrap_or(rest.len());
        if end == 0 {
            return Err(self.error("a name was expected"));
        }
        self.at += end;
        Ok(rest[..end].to_owned())
    }

    fn element(&mut self) -> Result<Element, XmlError> {
        if !self.rest().starts_with('<') {
            return Err(self.error("an element was expected"));
        }
        if self.depth >= MOST_NESTING_DEPTH {
            return Err(self.error("elements are nested too deeply"));
        }
        self.at += 1;
        let mut element = Element {
            tag: self.name()?,
            ..Element::default()
        };
        loop {
            self.skip_whitespace();
            if self.rest().starts_with("/>") {
                self.at += 2;
                return Ok(element);
            }
            if self.rest().starts_with('>') {
                self.at += 1;
                break;
            }
            let attribute = self.attribute()?;
            element.attributes.push(attribute);
        }
        self.depth += 1;
        let content = self.content(&mut element);
        self.depth -= 1;
        content?;
        Ok(element)
    }

    fn attribute(&mut self) -> Result<(String, String), XmlError> {
        let name = self.name()?;
        self.skip_whitespace();
        if !self.rest().starts_with('=') {
            return Err(self.error("'=' was expected"));
        }
        self.at += 1;
        self.skip_whitespace();
        let quote = self
            .rest()
            .chars()
            .next()
            .filter(|c| *c == '"' || *c == '\'')
            .ok_or(self.error("a quote was expected"))?;
        self.at += 1;
        let end = self
            .rest()
            .find(quote)
            .ok_or(self.error("an attribute value is not closed"))?;
        let value = decode_entities(&self.rest()[..end]);
        self.at += end + 1;
        Ok((name, value))
    }

    /// Children and text up to the matching closing tag.
    fn content(&mut self, element: &mut Element) -> Result<(), XmlError> {
        loop {
            let rest = self.rest();
            let next = rest
                .find('<')
                .ok_or(self.error("an element is not closed"))?;
            element.text.push_str(&decode_entities(&rest[..next]));
            self.at += next;
            if self.rest().starts_with("</") {
                self.at += 2;
                let name = self.name()?;
                if name != element.tag {
                    return Err(self.error("a closing tag does not match"));
                }
                self.skip_whitespace();
                let closed = self.rest().starts_with('>');
                self.at += usize::from(closed);
                return if closed {
                    Ok(())
                } else {
                    Err(self.error("'>' was expected"))
                };
            }
            if self.rest().starts_with("<![CDATA[") {
                let start = self.at + "<![CDATA[".len();
                let end = self.text[start..]
                    .find("]]>")
                    .ok_or(self.error("CDATA is not closed"))?;
                element.text.push_str(&self.text[start..start + end]);
                self.at = start + end + "]]>".len();
            } else if !(self.skip_between("<!--", "-->") || self.skip_between("<?", "?>")) {
                let child = self.element()?;
                element.children.push(child);
            }
        }
    }
}

/// The five named entities and numeric character references; anything else is kept as written.
fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = reference_end(rest) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let decoded = match &rest[1..end] {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            entity => numeric_reference(entity),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Where the `;` closing a reference that starts at the front of the text is, when it is close enough.
fn reference_end(text: &str) -> Option<usize> {
    text.bytes()
        .take(MOST_REFERENCE_BYTES)
        .position(|b| b == b';')
}

fn numeric_reference(entity: &str) -> Option<char> {
    let number = entity.strip_prefix('#')?;
    let value = match number.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => number.parse().ok()?,
    };
    char::from_u32(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_elements_attributes_text_and_entities() {
        let doc = "<?xml version=\"1.0\"?>\n<!-- c --><a x='1' y=\"&lt;2&gt;\"><b>t &amp; u</b><c/><![CDATA[<raw>]]></a>";
        let root = parse_xml(doc).unwrap();
        assert_eq!((root.tag.as_str(), root.attribute("y")), ("a", Some("<2>")));
        assert_eq!(root.child("b").unwrap().text, "t & u");
        assert_eq!(root.children.len(), 2);
        assert_eq!(root.text, "<raw>");
    }

    #[test]
    fn malformed_documents_are_errors_and_every_cut_is_safe() {
        assert!(parse_xml("").is_err());
        assert_eq!(parse_xml("\u{feff}<a/>").unwrap().tag, "a");
        assert!(parse_xml("<a><b></a>").is_err());
        let doc = "<a k=\"v\"><b>text</b><!-- x --><c/></a>";
        for end in 0..doc.len() {
            let _ = parse_xml(&doc[..end]);
        }
    }

    #[test]
    fn hostile_nesting_is_an_error_not_a_stack_overflow() {
        let deep = format!("{}{}", "<a>".repeat(100_000), "</a>".repeat(100_000));
        assert!(parse_xml(&deep).is_err());
        let fine = format!("{}{}", "<a>".repeat(100), "</a>".repeat(100));
        assert!(parse_xml(&fine).is_ok());
    }

    #[test]
    fn a_run_of_ampersands_is_kept_and_a_later_entity_still_decodes() {
        let doc = format!("<a>{}&amp; &lt;</a>", "&".repeat(50_000));
        let root = parse_xml(&doc).unwrap();
        assert_eq!(root.text, format!("{}& <", "&".repeat(50_000)));
    }
}
