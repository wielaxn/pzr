//! The same document reader built four ways: the in-house one and one adapter per candidate crate. Each returns
//! the in-house `Element` tree (tag, attributes in order, children, text with entities decoded; comments, the
//! declaration and processing instructions skipped) so the trees can be compared and timed alike.

use pz_data::xml::{Element, parse_xml};

pub type Reader = fn(&str) -> Result<Element, String>;

/// Every reader by name, in the order the report prints them.
pub const READERS: [(&str, Reader); 4] = [
    ("in-house", in_house),
    ("quick-xml", quick),
    ("roxmltree", roxml),
    ("xmlparser", xmlp),
];

pub fn in_house(text: &str) -> Result<Element, String> {
    parse_xml(text).map_err(|e| e.to_string())
}

/// Attaches a finished element to its parent, or makes it the root when nothing is open.
fn attach(stack: &mut [Element], root: &mut Option<Element>, done: Element) -> Result<(), String> {
    match stack.last_mut() {
        Some(parent) => parent.children.push(done),
        None if root.is_none() => *root = Some(done),
        None => return Err("a second root element".into()),
    }
    Ok(())
}

pub fn quick(text: &str) -> Result<Element, String> {
    use quick_xml::XmlVersion;
    use quick_xml::escape::resolve_predefined_entity;
    use quick_xml::events::{BytesStart, Event};

    fn open(start: &BytesStart) -> Result<Element, String> {
        let mut element = Element {
            tag: start.name().as_ref().to_owned(),
            ..Element::default()
        };
        for attribute in start.attributes() {
            let attribute = attribute.map_err(|e| e.to_string())?;
            let key = attribute.key.as_ref().to_owned();
            let value = attribute
                .normalized_value_with(XmlVersion::Implicit1_0, 1, resolve_predefined_entity)
                .map_err(|e| e.to_string())?
                .into_owned();
            element.attributes.push((key, value));
        }
        Ok(element)
    }

    let mut reader = quick_xml::Reader::from_str(text);
    let (mut stack, mut root): (Vec<Element>, Option<Element>) = (Vec::new(), None);
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(start) => stack.push(open(&start)?),
            Event::Empty(start) => attach(&mut stack, &mut root, open(&start)?)?,
            Event::End(_) => {
                let done = stack.pop().ok_or("an unmatched closing tag")?;
                attach(&mut stack, &mut root, done)?;
            }
            Event::Text(t) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&t.xml10_content());
                }
            }
            Event::CData(c) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&c.xml10_content());
                }
            }
            Event::GeneralRef(r) => {
                let decoded = match r.resolve_char_ref().map_err(|e| e.to_string())? {
                    Some(c) => c.to_string(),
                    None => resolve_predefined_entity(&r)
                        .map(str::to_owned)
                        .unwrap_or_else(|| format!("&{};", &*r)),
                };
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&decoded);
                }
            }
            Event::Eof => break,
            Event::Comment(_) | Event::Decl(_) | Event::PI(_) | Event::DocType(_) => {}
        }
    }
    if !stack.is_empty() {
        return Err("an element is not closed".into());
    }
    root.ok_or_else(|| "no root element".into())
}

pub fn roxml(text: &str) -> Result<Element, String> {
    fn convert(node: roxmltree::Node) -> Element {
        let mut element = Element {
            tag: qualified(node.tag_name().namespace(), node.tag_name().name(), node),
            ..Element::default()
        };
        for attribute in node.attributes() {
            let name = qualified(attribute.namespace(), attribute.name(), node);
            element
                .attributes
                .push((name, attribute.value().to_owned()));
        }
        for child in node.children() {
            if child.is_text() {
                element.text.push_str(child.text().unwrap_or_default());
            } else if child.is_element() {
                element.children.push(convert(child));
            }
        }
        element
    }
    fn qualified(namespace: Option<&str>, local: &str, node: roxmltree::Node) -> String {
        match namespace.and_then(|ns| node.lookup_prefix(ns)) {
            Some(prefix) if !prefix.is_empty() => format!("{prefix}:{local}"),
            _ => local.to_owned(),
        }
    }
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..roxmltree::ParsingOptions::default()
    };
    let document =
        roxmltree::Document::parse_with_options(text, options).map_err(|e| e.to_string())?;
    Ok(convert(document.root_element()))
}

pub fn xmlp(text: &str) -> Result<Element, String> {
    use xmlparser::{ElementEnd, Token, Tokenizer};

    let (mut stack, mut root): (Vec<Element>, Option<Element>) = (Vec::new(), None);
    let mut pending: Option<Element> = None;
    for token in Tokenizer::from(text) {
        match token.map_err(|e| e.to_string())? {
            Token::ElementStart { prefix, local, .. } => {
                let tag = if prefix.is_empty() {
                    local.as_str().to_owned()
                } else {
                    format!("{}:{}", prefix.as_str(), local.as_str())
                };
                pending = Some(Element {
                    tag,
                    ..Element::default()
                });
            }
            Token::Attribute {
                prefix,
                local,
                value,
                ..
            } => {
                let name = if prefix.is_empty() {
                    local.as_str().to_owned()
                } else {
                    format!("{}:{}", prefix.as_str(), local.as_str())
                };
                let element = pending.as_mut().ok_or("an attribute outside a tag")?;
                element
                    .attributes
                    .push((name, decode_entities(value.as_str())));
            }
            Token::ElementEnd {
                end: ElementEnd::Open,
                ..
            } => {
                stack.push(pending.take().ok_or("a tag end without a tag")?);
            }
            Token::ElementEnd {
                end: ElementEnd::Empty,
                ..
            } => {
                let done = pending.take().ok_or("a tag end without a tag")?;
                attach(&mut stack, &mut root, done)?;
            }
            Token::ElementEnd {
                end: ElementEnd::Close(prefix, local),
                ..
            } => {
                let done = stack.pop().ok_or("an unmatched closing tag")?;
                let name = if prefix.is_empty() {
                    local.as_str().to_owned()
                } else {
                    format!("{}:{}", prefix.as_str(), local.as_str())
                };
                if done.tag != name {
                    return Err("a closing tag does not match".into());
                }
                attach(&mut stack, &mut root, done)?;
            }
            Token::Text { text } => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&decode_entities(text.as_str()));
                }
            }
            Token::Cdata { text, .. } => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(text.as_str());
                }
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err("an element is not closed".into());
    }
    root.ok_or_else(|| "no root element".into())
}

/// The five named entities and numeric references; xmlparser leaves them undecoded. Same rules as the in-house
/// reader so the adapters differ only in how they split the document.
fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = rest.find(';') else { break };
        let decoded = match &rest[1..end] {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            other => other.strip_prefix('#').and_then(|n| {
                let value = match n.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => n.parse().ok()?,
                };
                char::from_u32(value)
            }),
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

/// How long each crate takes to only split the document, with no tree built (an upper bound for any adapter).
pub fn tokenize_only(name: &str, text: &str) -> usize {
    match name {
        "quick-xml" => {
            let mut reader = quick_xml::Reader::from_str(text);
            let mut count = 0;
            while let Ok(event) = reader.read_event() {
                if matches!(event, quick_xml::events::Event::Eof) {
                    break;
                }
                count += 1;
            }
            count
        }
        "roxmltree" => roxmltree::Document::parse(text).map_or(0, |d| d.descendants().count()),
        "xmlparser" => xmlparser::Tokenizer::from(text)
            .filter(Result::is_ok)
            .count(),
        _ => 0,
    }
}
