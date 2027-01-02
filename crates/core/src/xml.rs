//! Lossless XML tree (ADR 0012).
//!
//! The reader keeps the source bytes of each tag, text run, comment and
//! declaration. A document that nobody changed writes the same bytes again.
//! A change to the name or the attributes of an element drops the source
//! bytes of its start tag, and the writer then makes a new start tag.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

/// The namespace URI of the RSS 2.0 iTunes extension.
pub const ITUNES_NS: &str = "http://www.itunes.com/dtds/podcast-1.0.dtd";

/// The namespace URI that the Podcasting 2.0 specification gives.
pub const PODCAST_NS: &str = "https://podcastindex.org/namespace/1.0";

/// Namespace URIs that feeds use for the Podcasting 2.0 namespace.
///
/// Some generators declare the URL of the specification document instead of
/// the namespace URI. The reader treats each of these as the podcast namespace.
pub const PODCAST_NS_ALIASES: [&str; 3] = [
    PODCAST_NS,
    "https://github.com/Podcastindex-org/podcast-namespace/blob/main/docs/1.0.md",
    "http://podcastindex.org/namespace/1.0",
];

/// The namespace URI of Atom.
pub const ATOM_NS: &str = "http://www.w3.org/2005/Atom";

/// A namespace that the feed model knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ns {
    /// No namespace: the plain RSS 2.0 elements.
    None,
    /// The iTunes extension.
    Itunes,
    /// The Podcasting 2.0 namespace, with each alias URI.
    Podcast,
    /// Atom.
    Atom,
}

impl Ns {
    /// True when `uri` is a URI of this namespace.
    #[must_use]
    pub fn matches(self, uri: Option<&str>) -> bool {
        match self {
            Ns::None => uri.is_none(),
            Ns::Itunes => uri == Some(ITUNES_NS),
            Ns::Podcast => uri.is_some_and(|u| PODCAST_NS_ALIASES.contains(&u)),
            Ns::Atom => uri == Some(ATOM_NS),
        }
    }

    /// The URI and the default prefix to declare when a document has no
    /// declaration for this namespace.
    #[must_use]
    pub fn declaration(self) -> Option<(&'static str, &'static str)> {
        match self {
            Ns::None => None,
            Ns::Itunes => Some(("itunes", ITUNES_NS)),
            Ns::Podcast => Some(("podcast", PODCAST_NS)),
            Ns::Atom => Some(("atom", ATOM_NS)),
        }
    }
}

/// An error from [`Document::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    position: u64,
    message: String,
}

impl ParseError {
    fn new(position: u64, message: impl Into<String>) -> Self {
        Self {
            position,
            message: message.into(),
        }
    }

    /// The byte offset in the source where the reader stopped.
    #[must_use]
    pub fn position(&self) -> u64 {
        self.position
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "XML error at byte {}: {}", self.position, self.message)
    }
}

impl std::error::Error for ParseError {}

/// A parsed XML document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// True when the source starts with a UTF-8 byte order mark.
    bom: bool,
    prolog: Vec<Node>,
    root: Element,
    epilog: Vec<Node>,
}

/// One node in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// An element.
    Element(Element),
    /// Character data, escaped or in a CDATA section.
    Text(Text),
    /// A comment, a processing instruction, the XML declaration or a
    /// document type, kept as its source bytes.
    Markup(String),
}

/// The XML white space at the ends of a modeled text value (ADR 0061 item 1).
pub(crate) const XML_SPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// The form of a kept character in a source value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// The source wrote the entity or a character reference.
    Entity,
    /// The source wrote the character itself.
    Literal,
}

/// The form that a source value uses for each kept character (ADR 0115).
///
/// `None` means that the source has no form for that character. The writer
/// then uses the entity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct EscapeForm {
    apos: Option<Form>,
    quot: Option<Form>,
    gt: Option<Form>,
}

impl EscapeForm {
    /// Read the form of each kept character from raw source text.
    ///
    /// The first occurrence of a character, or of a reference to it, gives
    /// the form.
    fn of_raw(raw: &str) -> Self {
        let mut form = Self::default();
        let mut rest = raw;
        while let Some(c) = rest.chars().next() {
            let (found, used) = if c == '&' {
                match rest.find(';').and_then(|semi| {
                    let name = &rest[1..semi];
                    let ch = if let Some(number) = name.strip_prefix('#') {
                        let code = match number.strip_prefix(['x', 'X']) {
                            Some(hex) => u32::from_str_radix(hex, 16).ok(),
                            None => number.parse().ok(),
                        };
                        char::from_u32(code?)?
                    } else {
                        resolve_predefined_entity(name)?.chars().next()?
                    };
                    Some((ch, semi + 1))
                }) {
                    Some((ch, used)) => (Some((ch, Form::Entity)), used),
                    None => (None, 1),
                }
            } else {
                (Some((c, Form::Literal)), c.len_utf8())
            };
            if let Some((ch, how)) = found {
                let slot = match ch {
                    '\'' => Some(&mut form.apos),
                    '"' => Some(&mut form.quot),
                    '>' => Some(&mut form.gt),
                    _ => None,
                };
                if let Some(slot) = slot {
                    slot.get_or_insert(how);
                }
            }
            rest = &rest[used..];
        }
        form
    }
}

/// Escape a value for the writer.
///
/// The function always writes `&amp;` and `&lt;`, and `&quot;` in an
/// attribute. It writes each other kept character in the form of `form`.
/// Text cannot contain the literal string `]]>`, so a `>` after `]]` in
/// text is always `&gt;`.
fn escape_with(value: &str, form: EscapeForm, attribute: bool) -> Cow<'_, str> {
    if !value.contains(['&', '<', '>', '\'', '"']) {
        return Cow::Borrowed(value);
    }
    let mut out = String::with_capacity(value.len() + 8);
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '"' if attribute || form.quot != Some(Form::Literal) => out.push_str("&quot;"),
            '\'' if form.apos != Some(Form::Literal) => out.push_str("&apos;"),
            '>' if form.gt != Some(Form::Literal) || (!attribute && out.ends_with("]]")) => {
                out.push_str("&gt;");
            }
            other => out.push(other),
        }
    }
    Cow::Owned(out)
}

/// Character data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    raw: String,
    cdata: bool,
}

impl Text {
    /// Make escaped character data from a plain value.
    #[must_use]
    pub fn new(value: &str) -> Self {
        Self::with_form(value, EscapeForm::default())
    }

    /// Make escaped character data in the escape form of a source value.
    #[must_use]
    pub(crate) fn with_form(value: &str, form: EscapeForm) -> Self {
        Self {
            raw: escape_with(value, form, false).into_owned(),
            cdata: false,
        }
    }

    /// Make a CDATA section from a plain value.
    ///
    /// A value that contains `]]>` cannot be in one CDATA section, so the
    /// function gives escaped character data for it.
    #[must_use]
    pub fn new_cdata(value: &str) -> Self {
        if value.contains("]]>") {
            return Self::new(value);
        }
        Self {
            raw: value.to_owned(),
            cdata: true,
        }
    }

    /// The value with each entity reference resolved.
    ///
    /// An entity that XML does not define, such as `&nbsp;`, stays as written.
    #[must_use]
    pub fn value(&self) -> Cow<'_, str> {
        if self.cdata {
            return Cow::Borrowed(&self.raw);
        }
        unescape_tolerant(&self.raw)
    }

    /// True when the source wrote this text as a CDATA section.
    #[must_use]
    pub fn is_cdata(&self) -> bool {
        self.cdata
    }

    fn is_whitespace(&self) -> bool {
        !self.cdata && self.raw.chars().all(char::is_whitespace)
    }

    fn write(&self, out: &mut String) {
        if self.cdata {
            out.push_str("<![CDATA[");
            out.push_str(&self.raw);
            out.push_str("]]>");
        } else {
            out.push_str(&self.raw);
        }
    }
}

/// An attribute with its value resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    name: String,
    value: String,
    namespace: Option<String>,
    /// The escape form of the source text of the value.
    form: EscapeForm,
}

impl Attribute {
    /// The qualified name, as the source wrote it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value with each entity reference resolved.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }
}

/// The source form of the end of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
enum SourceEnd {
    /// The element is new. The writer makes its tags.
    None,
    /// The source wrote an empty-element tag.
    SelfClosing,
    /// The source bytes of the end tag.
    Tag(String),
}

/// An element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    name: String,
    namespace: Option<String>,
    attributes: Vec<Attribute>,
    children: Vec<Node>,
    /// The source bytes of the start tag, or `None` after a change.
    source_start: Option<String>,
    source_end: SourceEnd,
    /// The space before `/>` in the source, such as `" "`. A changed start
    /// tag keeps it, so that a change of an attribute does not change it.
    close_gap: String,
    /// True for an element that the writer made, not the parser.
    created: bool,
}

impl Element {
    /// Make an element with no attributes and no children.
    ///
    /// `name` is the qualified name and `namespace` is the URI that its
    /// prefix has in the document.
    #[must_use]
    pub fn new(name: impl Into<String>, namespace: Option<String>) -> Self {
        Self {
            name: name.into(),
            namespace,
            attributes: Vec::new(),
            children: Vec::new(),
            source_start: None,
            source_end: SourceEnd::None,
            close_gap: String::new(),
            created: true,
        }
    }

    /// The qualified name, as the source wrote it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The local name, without a prefix.
    #[must_use]
    pub fn local_name(&self) -> &str {
        self.name.rsplit(':').next().unwrap_or(&self.name)
    }

    /// The namespace URI of the element.
    #[must_use]
    pub fn namespace(&self) -> Option<&str> {
        self.namespace.as_deref()
    }

    /// True when the element has this namespace and local name.
    #[must_use]
    pub fn is(&self, ns: Ns, local: &str) -> bool {
        self.local_name() == local && ns.matches(self.namespace())
    }

    /// The attributes in source sequence.
    #[must_use]
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }

    /// The value of an attribute by its qualified name.
    #[must_use]
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.value.as_str())
    }

    /// Set, add or remove an attribute.
    ///
    /// The element keeps its source bytes when the value does not change.
    pub fn set_attribute(&mut self, name: &str, value: Option<&str>) {
        let position = self.attributes.iter().position(|a| a.name == name);
        match (position, value) {
            (Some(i), Some(v)) if self.attributes[i].value == v => {}
            (Some(i), Some(v)) => {
                v.clone_into(&mut self.attributes[i].value);
                self.drop_start_tag();
            }
            (Some(i), None) => {
                self.attributes.remove(i);
                self.drop_start_tag();
            }
            (None, Some(v)) => {
                self.attributes.push(Attribute {
                    name: name.to_owned(),
                    value: v.to_owned(),
                    namespace: None,
                    form: EscapeForm::default(),
                });
                self.drop_start_tag();
            }
            (None, None) => {}
        }
    }

    /// The child nodes.
    #[must_use]
    pub fn children(&self) -> &[Node] {
        &self.children
    }

    /// The child nodes, for a change.
    pub fn children_mut(&mut self) -> &mut Vec<Node> {
        &mut self.children
    }

    /// The child elements.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            _ => None,
        })
    }

    /// The first child element with this namespace and local name.
    #[must_use]
    pub fn child(&self, ns: Ns, local: &str) -> Option<&Element> {
        self.elements().find(|e| e.is(ns, local))
    }

    /// The text of the element: all its character data, joined.
    #[must_use]
    pub fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|n| match n {
                Node::Text(t) => Some(t.value()),
                _ => None,
            })
            .collect()
    }

    /// Replace the character data and keep the other child nodes.
    ///
    /// Use CDATA if the source uses it and the new text fits in one section.
    /// The element keeps its source bytes when the text stays the same.
    pub fn set_text(&mut self, value: &str) {
        if self.text() == value {
            return;
        }
        if value.is_empty() {
            self.children.retain(|node| !matches!(node, Node::Text(_)));
            return;
        }
        let first_text = self.children.iter().position(|node| {
            matches!(node, Node::Text(text) if !text.value().trim_matches(XML_SPACE).is_empty())
        });
        let position = self.children[..first_text.unwrap_or(0)]
            .iter()
            .filter(|node| !matches!(node, Node::Text(_)))
            .count();
        let cdata = self.children.iter().any(|n| match n {
            Node::Text(t) => t.cdata,
            _ => false,
        });
        let text = if cdata {
            Text::new_cdata(value)
        } else {
            let source: String = self
                .children
                .iter()
                .filter_map(|n| match n {
                    Node::Text(t) if !t.cdata => Some(t.raw.as_str()),
                    _ => None,
                })
                .collect();
            Text::with_form(value, EscapeForm::of_raw(&source))
        };
        self.children.retain(|node| !matches!(node, Node::Text(_)));
        self.children.insert(position, Node::Text(text));
    }

    fn drop_start_tag(&mut self) {
        self.source_start = None;
    }

    fn write(&self, out: &mut String, spans: &mut Option<Spans>) {
        let slot = spans.as_mut().map(|s| s.open(out.len()));
        let tag_end = self.write_inner(out, spans);
        if let (Some(spans), Some(slot)) = (spans.as_mut(), slot) {
            spans.close(slot, tag_end, out.len());
        }
    }

    /// Write the element. Gives the byte offset where its start tag ends.
    fn write_inner(&self, out: &mut String, spans: &mut Option<Spans>) -> usize {
        match (&self.source_start, &self.source_end) {
            (Some(start), SourceEnd::SelfClosing) if self.children.is_empty() => {
                out.push_str(start);
            }
            (Some(start), SourceEnd::Tag(_)) => out.push_str(start),
            _ if self.children.is_empty() && !matches!(self.source_end, SourceEnd::Tag(_)) => {
                self.write_new_start(out, true);
                return out.len();
            }
            _ => self.write_new_start(out, false),
        }
        let tag_end = out.len();
        if self.children.is_empty() && matches!(self.source_end, SourceEnd::SelfClosing) {
            return tag_end;
        }
        write_nodes(&self.children, out, spans);
        if let SourceEnd::Tag(end) = &self.source_end {
            out.push_str(end);
        } else {
            out.push_str("</");
            out.push_str(&self.name);
            out.push('>');
        }
        tag_end
    }

    fn write_new_start(&self, out: &mut String, empty: bool) {
        out.push('<');
        out.push_str(&self.name);
        for a in &self.attributes {
            out.push(' ');
            out.push_str(&a.name);
            out.push_str("=\"");
            out.push_str(&escape_with(&a.value, a.form, true));
            out.push('"');
        }
        if empty {
            out.push_str(&self.close_gap);
            out.push_str("/>");
        } else {
            out.push('>');
        }
    }
}

/// The whitespace before `/>` at the end of a start tag.
fn close_gap(raw: &str) -> String {
    raw.strip_suffix("/>").map_or_else(String::new, |before| {
        before[before.trim_end().len()..].to_owned()
    })
}

/// Resolve entity references and keep each unknown reference as written.
fn unescape_tolerant(raw: &str) -> Cow<'_, str> {
    if !raw.contains('&') {
        return Cow::Borrowed(raw);
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let resolved = rest.find(';').and_then(|semi| {
            let name = &rest[1..semi];
            let value = if let Some(number) = name.strip_prefix('#') {
                let code = match number.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => number.parse().ok(),
                };
                char::from_u32(code?)?.to_string()
            } else {
                resolve_predefined_entity(name)?.to_owned()
            };
            Some((value, semi + 1))
        });
        if let Some((value, used)) = resolved {
            out.push_str(&value);
            rest = &rest[used..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn write_nodes(nodes: &[Node], out: &mut String, spans: &mut Option<Spans>) {
    let mut index = 0;
    for node in nodes {
        match node {
            Node::Element(e) => {
                if let Some(spans) = spans.as_mut() {
                    spans.path.push(index);
                }
                e.write(out, spans);
                if let Some(spans) = spans.as_mut() {
                    spans.path.pop();
                }
                index += 1;
            }
            Node::Text(t) => t.write(out),
            Node::Markup(m) => out.push_str(m),
        }
    }
}

/// The place of one element in the text that [`Document::write_with_spans`]
/// gives (ADR 0114 item 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementSpan {
    /// The index of each element on the way from the root: the position
    /// among the child elements of the parent. The root has an empty path.
    pub path: Vec<usize>,
    /// The byte offset where the start tag begins.
    pub start: usize,
    /// The byte offset where the start tag ends.
    pub tag_end: usize,
    /// The byte offset where the element ends, after its end tag.
    pub end: usize,
}

/// The recorder of the element spans of one write.
struct Spans {
    path: Vec<usize>,
    found: Vec<ElementSpan>,
}

impl Spans {
    /// Record the start of an element. Gives the slot to close.
    fn open(&mut self, start: usize) -> usize {
        self.found.push(ElementSpan {
            path: self.path.clone(),
            start,
            tag_end: start,
            end: start,
        });
        self.found.len() - 1
    }

    fn close(&mut self, slot: usize, tag_end: usize, end: usize) {
        self.found[slot].tag_end = tag_end;
        self.found[slot].end = end;
    }
}

impl Document {
    /// Parse a UTF-8 document.
    ///
    /// # Errors
    ///
    /// Gives a [`ParseError`] when the source is not well-formed XML or has
    /// no root element.
    pub fn parse(source: &str) -> Result<Self, ParseError> {
        let (bom, source) = match source.strip_prefix('\u{feff}') {
            Some(rest) => (true, rest),
            None => (false, source),
        };
        let mut doc = Parser::new(source).run()?;
        doc.bom = bom;
        Ok(doc)
    }

    /// Parse bytes. The bytes must be UTF-8 (ADR 0012).
    ///
    /// # Errors
    ///
    /// Gives a [`ParseError`] when the bytes are not UTF-8 or not
    /// well-formed XML.
    pub fn parse_bytes(source: &[u8]) -> Result<Self, ParseError> {
        let text = std::str::from_utf8(source).map_err(|e| {
            ParseError::new(
                u64::try_from(e.valid_up_to()).unwrap_or(u64::MAX),
                "the feed is not UTF-8",
            )
        })?;
        Self::parse(text)
    }

    /// The root element.
    #[must_use]
    pub fn root(&self) -> &Element {
        &self.root
    }

    /// The root element, for a change.
    pub fn root_mut(&mut self) -> &mut Element {
        &mut self.root
    }

    /// Write the document.
    #[must_use]
    pub fn write(&self) -> String {
        self.write_recorded(&mut None)
    }

    /// Write the document, and give the byte range of each element in the
    /// text. The text is the text of [`Document::write`].
    #[must_use]
    pub fn write_with_spans(&self) -> (String, Vec<ElementSpan>) {
        let mut spans = Some(Spans {
            path: Vec::new(),
            found: Vec::new(),
        });
        let text = self.write_recorded(&mut spans);
        (text, spans.map(|s| s.found).unwrap_or_default())
    }

    fn write_recorded(&self, spans: &mut Option<Spans>) -> String {
        let mut out = String::new();
        if self.bom {
            out.push('\u{feff}');
        }
        write_nodes(&self.prolog, &mut out, &mut None);
        self.root.write(&mut out, spans);
        write_nodes(&self.epilog, &mut out, &mut None);
        out
    }
}

/// Namespace declarations in scope for one element.
type Scope = Vec<(String, String)>;

fn namespace_in<'a>(scope: &'a Scope, prefix: &str) -> Option<&'a str> {
    scope
        .iter()
        .rev()
        .find(|(name, _)| name == prefix)
        .map(|(_, uri)| uri.as_str())
        .filter(|uri| !uri.is_empty())
}

/// Keep namespace bindings when a source element moves into a new scope.
pub(crate) fn declare_namespaces(root: &mut Element) {
    fn declare(element: &mut Element, scope: &mut Scope) {
        let prior = scope.len();
        scope.extend(element.attributes().iter().filter_map(|attr| {
            let prefix = if attr.name() == "xmlns" {
                ""
            } else {
                attr.name().strip_prefix("xmlns:")?
            };
            Some((prefix.to_owned(), attr.value().to_owned()))
        }));
        let prefix = element.name().rsplit_once(':').map_or("", |(p, _)| p);
        let binding = |prefix, uri: Option<&str>| {
            (namespace_in(scope, prefix) != uri).then(|| {
                let name = if prefix.is_empty() {
                    "xmlns".to_owned()
                } else {
                    format!("xmlns:{prefix}")
                };
                (name, prefix.to_owned(), uri.unwrap_or_default().to_owned())
            })
        };
        let mut missing = Vec::new();
        if (prefix.is_empty() || element.namespace().is_some())
            && let Some(binding) = binding(prefix, element.namespace())
        {
            missing.push(binding);
        }
        missing.extend(element.attributes().iter().filter_map(|attr| {
            let (prefix, _) = attr.name().rsplit_once(':')?;
            binding(prefix, Some(attr.namespace.as_deref()?))
        }));
        for (name, prefix, uri) in missing {
            element.set_attribute(&name, Some(&uri));
            scope.push((prefix, uri));
        }
        for child in element.children_mut() {
            if let Node::Element(child) = child {
                declare(child, scope);
            }
        }
        scope.truncate(prior);
    }
    declare(root, &mut Scope::new());
}

struct Parser<'s> {
    source: &'s str,
    reader: Reader<&'s [u8]>,
    /// Open elements, from the root to the current element.
    stack: Vec<(Element, Scope)>,
    prolog: Vec<Node>,
    epilog: Vec<Node>,
    root: Option<Element>,
}

impl<'s> Parser<'s> {
    fn new(source: &'s str) -> Self {
        let mut reader = Reader::from_str(source);
        reader.config_mut().trim_text(false);
        reader.config_mut().check_end_names = true;
        Self {
            source,
            reader,
            stack: Vec::new(),
            prolog: Vec::new(),
            epilog: Vec::new(),
            root: None,
        }
    }

    fn error(&self, message: impl Into<String>) -> ParseError {
        ParseError::new(self.reader.buffer_position(), message)
    }

    fn run(mut self) -> Result<Document, ParseError> {
        loop {
            let start = self.position();
            let event = self
                .reader
                .read_event()
                .map_err(|e| ParseError::new(self.reader.error_position(), e.to_string()))?;
            let raw = &self.source[start..self.position()];
            match event {
                Event::Start(tag) => {
                    let (element, scope) = self.open(&tag, raw)?;
                    self.stack.push((element, scope));
                }
                Event::Empty(tag) => {
                    let (mut element, _) = self.open(&tag, raw)?;
                    element.source_end = SourceEnd::SelfClosing;
                    self.attach(Node::Element(element))?;
                }
                Event::End(_) => {
                    let (mut element, _) = self
                        .stack
                        .pop()
                        .ok_or_else(|| self.error("end tag without a start tag"))?;
                    element.source_end = SourceEnd::Tag(raw.to_owned());
                    self.attach(Node::Element(element))?;
                }
                Event::Text(_) | Event::GeneralRef(_) => self.attach_text(raw)?,
                Event::CData(data) => {
                    self.attach(Node::Text(Text {
                        raw: (*data).to_owned(),
                        cdata: true,
                    }))?;
                }
                Event::Decl(declaration) => {
                    if let Some(encoding) = declaration.encoding() {
                        let encoding = encoding.map_err(|error| self.error(error.to_string()))?;
                        if !encoding.eq_ignore_ascii_case("UTF-8") {
                            return Err(self.error("the feed is not UTF-8"));
                        }
                    }
                    self.attach(Node::Markup(raw.to_owned()))?;
                }
                Event::Comment(_) | Event::PI(_) | Event::DocType(_) => {
                    self.attach(Node::Markup(raw.to_owned()))?;
                }
                Event::Eof => break,
            }
        }
        if !self.stack.is_empty() {
            return Err(self.error("the document ends before the root element closes"));
        }
        let root = self
            .root
            .take()
            .ok_or_else(|| self.error("the document has no root element"))?;
        Ok(Document {
            bom: false,
            prolog: self.prolog,
            root,
            epilog: self.epilog,
        })
    }

    fn position(&self) -> usize {
        usize::try_from(self.reader.buffer_position()).unwrap_or(usize::MAX)
    }

    fn open(&self, tag: &BytesStart<'_>, raw: &str) -> Result<(Element, Scope), ParseError> {
        let name = tag.name().as_ref().to_owned();
        let mut scope = self
            .stack
            .last()
            .map(|(_, s)| s.clone())
            .unwrap_or_default();
        let mut attributes = Vec::new();
        for attribute in tag.attributes() {
            let attribute = attribute.map_err(|e| self.error(e.to_string()))?;
            let key = attribute.key.as_ref().to_owned();
            let form = EscapeForm::of_raw(&attribute.value);
            // An entity that XML does not define stays as written, as in text.
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_or_else(|_| attribute.value.to_string(), Cow::into_owned);
            if key == "xmlns" {
                scope.push((String::new(), value.clone()));
            } else if let Some(prefix) = key.strip_prefix("xmlns:") {
                scope.push((prefix.to_owned(), value.clone()));
            }
            attributes.push(Attribute {
                name: key,
                value,
                namespace: None,
                form,
            });
        }
        for attr in &mut attributes {
            if let Some((prefix, _)) = attr.name.rsplit_once(':')
                && prefix != "xmlns"
                && prefix != "xml"
            {
                attr.namespace = namespace_in(&scope, prefix).map(str::to_owned);
            }
        }
        let prefix = name.rsplit_once(':').map_or("", |(p, _)| p);
        let namespace = namespace_in(&scope, prefix).map(str::to_owned);
        let element = Element {
            name,
            namespace,
            attributes,
            children: Vec::new(),
            source_start: Some(raw.to_owned()),
            source_end: SourceEnd::None,
            close_gap: close_gap(raw),
            created: false,
        };
        Ok((element, scope))
    }

    fn attach_text(&mut self, raw: &str) -> Result<(), ParseError> {
        let siblings = match self.stack.last_mut() {
            Some((parent, _)) => &mut parent.children,
            None if self.root.is_none() => &mut self.prolog,
            None => &mut self.epilog,
        };
        if let Some(Node::Text(text)) = siblings.last_mut()
            && !text.cdata
        {
            text.raw.push_str(raw);
            return Ok(());
        }
        self.attach(Node::Text(Text {
            raw: raw.to_owned(),
            cdata: false,
        }))
    }

    fn attach(&mut self, node: Node) -> Result<(), ParseError> {
        if let Some((parent, _)) = self.stack.last_mut() {
            parent.children.push(node);
            return Ok(());
        }
        match node {
            Node::Element(element) => {
                if self.root.is_some() {
                    return Err(self.error("the document has more than one root element"));
                }
                self.root = Some(element);
            }
            Node::Text(text) if !text.is_whitespace() => {
                return Err(self.error("text outside the root element"));
            }
            other if self.root.is_none() => self.prolog.push(other),
            other => self.epilog.push(other),
        }
        Ok(())
    }
}

/// Remove the child at `index`, with the whitespace text before it.
///
/// This keeps the layout of the parent when an element goes out.
pub(crate) fn remove_child(children: &mut Vec<Node>, index: usize) {
    children.remove(index);
    if index > 0
        && let Some(Node::Text(text)) = children.get(index - 1)
        && text.is_whitespace()
    {
        children.remove(index - 1);
    }
}

/// The whitespace text just before the child at `index`, if there is one.
///
/// The writer copies it before a new element, so that the new element has
/// the indentation of its neighbors.
/// The attribute names of source elements of each qualified name, in sequence.
pub(crate) fn attribute_orders(root: &Element) -> HashMap<String, Vec<String>> {
    fn walk(element: &Element, orders: &mut HashMap<String, Vec<String>>) {
        if !element.created && !element.attributes.is_empty() {
            let order = orders.entry(element.name.clone()).or_default();
            for (index, attribute) in element.attributes.iter().enumerate() {
                if order.contains(&attribute.name) {
                    continue;
                }
                let prior = element.attributes[..index]
                    .iter()
                    .rev()
                    .find_map(|candidate| order.iter().position(|name| name == &candidate.name));
                let next = element.attributes[index + 1..]
                    .iter()
                    .find_map(|candidate| order.iter().position(|name| name == &candidate.name));
                let position = prior
                    .map(|position| position + 1)
                    .or(next)
                    .unwrap_or(order.len());
                order.insert(position, attribute.name.clone());
            }
        }
        for node in &element.children {
            if let Node::Element(child) = node {
                walk(child, orders);
            }
        }
    }
    let mut orders = HashMap::new();
    walk(root, &mut orders);
    orders
}

/// Give each element that the writer made the attribute sequence of the
/// first source element with the same name. An attribute that the source
/// element does not have goes after the others, in its own sequence.
pub(crate) fn order_new_attributes(element: &mut Element, orders: &HashMap<String, Vec<String>>) {
    if element.created
        && let Some(order) = orders.get(&element.name)
    {
        element.attributes.sort_by_key(|a| {
            order
                .iter()
                .position(|name| *name == a.name)
                .unwrap_or(usize::MAX)
        });
    }
    for node in &mut element.children {
        if let Node::Element(child) = node {
            order_new_attributes(child, orders);
        }
    }
}

/// Give a new child element, and each new element in it, the indentation
/// and the close style of the document.
///
/// The indentation step is the difference between the space before the new
/// child and the space before the end tag of `parent`. The space before
/// `/>` comes from the first element in `parent` that closes itself. A
/// compact parent, with no such space, does not change.
pub(crate) fn format_new(parent: &mut Element, index: usize) {
    let Some(Node::Text(outer)) = indent_before(&parent.children, index) else {
        return;
    };
    let closing = match parent.children.last() {
        Some(Node::Text(t)) if t.is_whitespace() => t.raw.clone(),
        _ => return,
    };
    let Some(unit) = outer.raw.strip_prefix(closing.as_str()).map(str::to_owned) else {
        return;
    };
    if unit.is_empty() {
        return;
    }
    let gap = find_close_gap(parent).unwrap_or_default();
    if let Some(Node::Element(child)) = parent.children.get_mut(index) {
        indent_tree(child, &outer.raw, &unit, &gap);
    }
}

fn find_close_gap(element: &Element) -> Option<String> {
    element.children.iter().find_map(|n| match n {
        Node::Element(e) if e.source_start.as_deref().is_some_and(|s| s.ends_with("/>")) => {
            Some(e.close_gap.clone())
        }
        Node::Element(e) => find_close_gap(e),
        _ => None,
    })
}

fn indent_tree(element: &mut Element, outer: &str, unit: &str, gap: &str) {
    if element.source_start.is_some() {
        return;
    }
    if element.children.is_empty() {
        gap.clone_into(&mut element.close_gap);
        return;
    }
    if !element
        .children
        .iter()
        .all(|n| matches!(n, Node::Element(_)))
    {
        return;
    }
    let inner = format!("{outer}{unit}");
    let mut children = Vec::with_capacity(element.children.len() * 2 + 1);
    for node in std::mem::take(&mut element.children) {
        children.push(Node::Text(Text::new(&inner)));
        let mut node = node;
        if let Node::Element(child) = &mut node {
            indent_tree(child, &inner, unit, gap);
        }
        children.push(node);
    }
    children.push(Node::Text(Text::new(outer)));
    element.children = children;
}

pub(crate) fn indent_before(children: &[Node], index: usize) -> Option<Node> {
    let node = children.get(index.checked_sub(1)?)?;
    match node {
        Node::Text(t) if t.is_whitespace() => Some(node.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spans_give_the_byte_range_of_each_element() {
        let source = "<?xml version=\"1.0\"?>\n<a x=\"1\">\n  <b/>\n  <c>t</c>\n</a>\n";
        let doc = Document::parse(source).unwrap();
        let (text, spans) = doc.write_with_spans();
        assert_eq!(text, doc.write());
        let range = |path: &[usize]| {
            let span = spans.iter().find(|s| s.path == path).unwrap();
            (&text[span.start..span.end], &text[span.start..span.tag_end])
        };
        assert_eq!(range(&[]).1, "<a x=\"1\">");
        assert_eq!(range(&[0]), ("<b/>", "<b/>"));
        assert_eq!(range(&[1]), ("<c>t</c>", "<c>"));
    }

    #[test]
    fn a_changed_attribute_keeps_the_space_before_the_close() {
        let mut doc = Document::parse("<rss><a x=\"1\" /><b x=\"1\"/></rss>").unwrap();
        for child in doc.root_mut().children_mut() {
            if let Node::Element(e) = child {
                e.set_attribute("x", Some("2"));
            }
        }
        assert_eq!(doc.write(), "<rss><a x=\"2\" /><b x=\"2\"/></rss>");
    }

    #[test]
    fn write_after_parse_keeps_the_source_bytes() {
        let source = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- c -->\n\
            <rss  version='2.0' xmlns:podcast=\"https://podcastindex.org/namespace/1.0\">\n\
            <channel><title><![CDATA[A & B]]></title><x a=\"1\"   />\
            <d>&lt;p&gt; &nbsp; &#233;</d></channel ></rss>\n";
        let doc = Document::parse(source).unwrap();
        assert_eq!(doc.write(), source);
    }

    #[test]
    fn a_byte_order_mark_stays() {
        let source = "\u{feff}<?xml version=\"1.0\"?>\n<a/>";
        assert_eq!(Document::parse(source).unwrap().write(), source);
    }

    #[test]
    fn text_value_resolves_entities_and_keeps_unknown_ones() {
        let doc = Document::parse("<a>&lt;p&gt; &nbsp;&#233;</a>").unwrap();
        assert_eq!(doc.root().text(), "<p> &nbsp;\u{e9}");
    }

    #[test]
    fn podcast_namespace_resolves_by_uri_not_by_prefix() {
        let doc = Document::parse(
            "<rss xmlns:p=\"https://podcastindex.org/namespace/1.0\" \
             xmlns:podcast=\"https://example.com/other\">\
             <p:guid/><podcast:guid/></rss>",
        )
        .unwrap();
        let children: Vec<_> = doc.root().elements().collect();
        assert!(children[0].is(Ns::Podcast, "guid"));
        assert!(!children[1].is(Ns::Podcast, "guid"));
    }

    #[test]
    fn github_namespace_alias_is_the_podcast_namespace() {
        let doc = Document::parse(
            "<rss xmlns:podcast=\"https://github.com/Podcastindex-org/podcast-namespace/blob/main/docs/1.0.md\">\
             <podcast:medium>music</podcast:medium></rss>",
        )
        .unwrap();
        assert!(doc.root().child(Ns::Podcast, "medium").is_some());
    }

    #[test]
    fn malformed_xml_gives_an_error() {
        assert!(Document::parse("<rss><channel></rss>").is_err());
        assert!(Document::parse("").is_err());
        assert!(Document::parse("<a></a><b></b>").is_err());
        assert!(Document::parse_bytes(b"<a>\xff</a>").is_err());
    }

    #[test]
    fn a_changed_attribute_makes_a_new_start_tag_only() {
        let mut doc = Document::parse("<a  x='1'><b>t</b></a >").unwrap();
        doc.root_mut().set_attribute("x", Some("2"));
        assert_eq!(doc.write(), "<a x=\"2\"><b>t</b></a >");
    }

    #[test]
    fn an_unchanged_attribute_keeps_the_source_bytes() {
        let mut doc = Document::parse("<a  x='1'/>").unwrap();
        doc.root_mut().set_attribute("x", Some("1"));
        assert_eq!(doc.write(), "<a  x='1'/>");
    }

    #[test]
    fn set_text_keeps_a_cdata_section() {
        let mut doc = Document::parse("<a><![CDATA[old]]></a>").unwrap();
        doc.root_mut().set_text("new & more");
        assert_eq!(doc.write(), "<a><![CDATA[new & more]]></a>");
    }

    fn changed_title(source: &str, value: &str) -> String {
        let mut doc = Document::parse(source).unwrap();
        doc.root_mut().set_text(value);
        doc.write()
    }

    #[test]
    fn changed_text_keeps_markup_in_sequence() {
        assert_eq!(
            changed_title("<t><!-- first -->Old<?keep data?><x  />more</t>", "New"),
            "<t><!-- first -->New<?keep data?><x  /></t>"
        );
    }

    #[test]
    fn text_without_a_source_value_goes_before_markup() {
        let changed = changed_title("<t> \n<!-- first --><?keep data?><x/></t>", "New");
        assert!(changed.contains("New<!-- first --><?keep data?><x/>"));
        assert_eq!(
            Document::parse(&changed).unwrap().root().text().trim(),
            "New"
        );
    }

    #[test]
    fn unchanged_text_keeps_child_elements() {
        let source = "<t>It's<x title='child'/><!-- note --></t>";
        assert_eq!(changed_title(source, "It's"), source);
    }

    #[test]
    fn empty_text_removes_all_character_data() {
        assert_eq!(
            changed_title("<t> \n<!-- note --><![CDATA[old]]><x/>end</t>", ""),
            "<t><!-- note --><x/></t>"
        );
    }

    #[test]
    fn changed_text_with_markup_keeps_cdata_or_escape_form() {
        assert_eq!(
            changed_title("<t>old<!-- note --><![CDATA[more]]></t>", "new & more"),
            "<t><![CDATA[new & more]]><!-- note --></t>"
        );
        assert_eq!(
            changed_title("<t><!-- note -->it's<x/>&gt;</t>", "it's >"),
            "<t><!-- note -->it's &gt;<x/></t>"
        );
    }

    #[test]
    fn a_changed_text_keeps_the_apostrophe_form_of_its_source() {
        assert_eq!(
            changed_title("<t>HeyCitizen's</t>", "HeyCitizen's Beats"),
            "<t>HeyCitizen's Beats</t>"
        );
        assert_eq!(
            changed_title("<t>HeyCitizen&apos;s</t>", "HeyCitizen's Beats"),
            "<t>HeyCitizen&apos;s Beats</t>"
        );
    }

    #[test]
    fn a_character_reference_gives_the_entity_form() {
        assert_eq!(
            changed_title("<t>It&#39;s</t>", "It's it"),
            "<t>It&apos;s it</t>"
        );
        assert_eq!(
            changed_title("<t>It&#x27;s</t>", "It's it"),
            "<t>It&apos;s it</t>"
        );
    }

    #[test]
    fn a_literal_greater_than_in_text_stays_literal() {
        assert_eq!(changed_title("<t>a > b</t>", "a > c"), "<t>a > c</t>");
        assert_eq!(changed_title("<t>a &gt; b</t>", "a > c"), "<t>a &gt; c</t>");
        assert_eq!(
            changed_title("<t>a > b</t>", "x]]> y > z"),
            "<t>x]]&gt; y > z</t>"
        );
    }

    #[test]
    fn a_changed_attribute_keeps_the_form_of_each_other_attribute() {
        for name in ["Joe's", "Joe&apos;s"] {
            let source = format!("<a name=\"{name}\" split=\"1\"/>");
            let mut doc = Document::parse(&source).unwrap();
            doc.root_mut().set_attribute("split", Some("2"));
            assert_eq!(doc.write(), format!("<a name=\"{name}\" split=\"2\"/>"));
        }
    }

    #[test]
    fn a_new_value_uses_the_entity_and_an_attribute_quote_is_escaped() {
        let mut doc = Document::parse("<a x='say \"hi\"'/>").unwrap();
        doc.root_mut().set_attribute("y", Some("Joe's"));
        doc.root_mut().set_attribute("x", Some("say \"yo\""));
        assert_eq!(
            doc.write(),
            "<a x=\"say &quot;yo&quot;\" y=\"Joe&apos;s\"/>"
        );
        let mut new = Element::new("t", None);
        new.set_text("It's \"q\"");
        let mut out = String::new();
        new.write(&mut out, &mut None);
        assert_eq!(out, "<t>It&apos;s &quot;q&quot;</t>");
    }
}
