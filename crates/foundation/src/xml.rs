//! A strict-enough XML 1.0 parser producing NSXMLParser
//! delegate events: elements with namespace processing,
//! attributes with DTD defaults, character data with entity
//! and character-reference expansion, CDATA, comments,
//! processing instructions, DOCTYPE declarations (element,
//! attribute-list, entity and notation, internal and
//! external subsets, parameter entities), external general
//! entities, and well-formedness errors with line and
//! column. Encodings: UTF-8, UTF-16LE/BE, ISO-8859-1,
//! Windows-1252 and US-ASCII, by BOM or XML declaration.

#[derive(Debug, Clone, PartialEq)]
pub enum XmlEventKind {
    StartDocument,
    EndDocument,
    StartElement {
        name: String,
        namespace_uri: Option<String>,
        qualified_name: Option<String>,
        attributes: Vec<(String, String)>,
    },
    EndElement {
        name: String,
        namespace_uri: Option<String>,
        qualified_name: Option<String>,
    },
    StartMappingPrefix {
        prefix: String,
        uri: String,
    },
    EndMappingPrefix {
        prefix: String,
    },
    Characters(String),
    IgnorableWhitespace(String),
    Comment(String),
    CData(Vec<u8>),
    ProcessingInstruction {
        target: String,
        data: String,
    },
    FoundElementDeclaration {
        name: String,
        model: String,
    },
    FoundAttributeDeclaration {
        name: String,
        element: String,
        attribute_type: String,
        default_value: Option<String>,
    },
    FoundInternalEntity {
        name: String,
        value: String,
    },
    FoundExternalEntity {
        name: String,
        public_id: Option<String>,
        system_id: String,
    },
    FoundUnparsedEntity {
        name: String,
        public_id: Option<String>,
        system_id: String,
        notation: String,
    },
    FoundNotation {
        name: String,
        public_id: Option<String>,
        system_id: Option<String>,
    },
    /// An external general entity the delegate may resolve
    /// through parser:resolveExternalEntityName:systemID:.
    ResolveExternalEntity {
        name: String,
        system_id: String,
    },
    Error {
        code: i64,
        description: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct XmlEvent {
    pub kind: XmlEventKind,
    pub line: i64,
    pub column: i64,
}

#[derive(Debug, Clone, Default)]
pub struct XmlConfig {
    pub process_namespaces: bool,
    pub report_prefixes: bool,
    pub resolve_external: bool,
    /// NSXMLParserExternalEntityResolvingPolicy:
    /// 0 never, 1 no network, 2 same origin only, 3 always.
    pub external_policy: i64,
    pub allowed_external_urls: Option<Vec<String>>,
    pub source_url: Option<String>,
    pub delegate_present: bool,
}

#[derive(Debug, Clone, Default)]
pub struct XmlOutcome {
    pub events: Vec<XmlEvent>,
    pub error: Option<(i64, String, i64, i64)>,
    pub public_id: Option<String>,
    pub system_id: Option<String>,
    pub end_line: i64,
    pub end_column: i64,
}

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_NS: &str = "http://www.w3.org/2000/xmlns/";
const MAX_EXPANSION: usize = 1_000_000;

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Entity {
    Internal(String),
    External {
        public_id: Option<String>,
        system_id: String,
    },
    Unparsed {
        system_id: String,
        notation: String,
    },
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct AttrDefault {
    element: String,
    name: String,
    value: Option<String>,
    fixed: bool,
}

#[derive(Debug, Clone)]
struct OpenElement {
    qualified: String,
    name: String,
    namespace_uri: Option<String>,
    qualified_name: Option<String>,
    /// Namespace bindings declared on this element, in
    /// declaration order: (prefix, uri). Empty prefix is the
    /// default namespace; empty uri undeclares it.
    bindings: Vec<(String, String)>,
    /// True when a DTD element declaration gives this
    /// element element-only content, so whitespace-only
    /// character data is ignorable whitespace.
    element_only: bool,
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    line: i64,
    column: i64,
    config: &'a XmlConfig,
    loader: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    events: Vec<XmlEvent>,
    entities: Vec<(String, Entity)>,
    param_entities: Vec<(String, Entity)>,
    attr_defaults: Vec<AttrDefault>,
    element_models: Vec<(String, String)>,
    stack: Vec<OpenElement>,
    root_seen: bool,
    root_closed: bool,
    doctype_seen: bool,
    public_id: Option<String>,
    system_id: Option<String>,
    expansion: usize,
    fragment: bool,
}

type XResult<T> = Result<T, (i64, String, i64, i64)>;

pub fn parse_document(
    bytes: &[u8],
    config: &XmlConfig,
    loader: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> XmlOutcome {
    parse_inner(bytes, config, loader, false)
}

/// Parse external-entity content: character data and
/// elements with no single-root requirement.
pub fn parse_fragment(
    bytes: &[u8],
    config: &XmlConfig,
    loader: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> XmlOutcome {
    parse_inner(bytes, config, loader, true)
}

fn parse_inner(
    bytes: &[u8],
    config: &XmlConfig,
    loader: &dyn Fn(&str) -> Option<Vec<u8>>,
    fragment: bool,
) -> XmlOutcome {
    let text = match decode_bytes(bytes) {
        Ok(text) => text,
        Err((code, description)) => {
            return XmlOutcome {
                events: Vec::new(),
                error: Some((code, description, 1, 1)),
                public_id: None,
                system_id: None,
                end_line: 1,
                end_column: 1,
            };
        }
    };
    // XML line-ending normalization.
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut parser = Parser {
        chars: text.chars().collect(),
        pos: 0,
        line: 1,
        column: 1,
        config,
        loader,
        events: Vec::new(),
        entities: Vec::new(),
        param_entities: Vec::new(),
        attr_defaults: Vec::new(),
        element_models: Vec::new(),
        stack: Vec::new(),
        root_seen: fragment,
        root_closed: false,
        doctype_seen: false,
        public_id: None,
        system_id: None,
        expansion: 0,
        fragment,
    };
    let error = parser.run().err();
    XmlOutcome {
        events: parser.events,
        error,
        public_id: parser.public_id,
        system_id: parser.system_id,
        end_line: parser.line,
        end_column: parser.column,
    }
}

/// Decode by BOM, else by the XML declaration encoding,
/// else UTF-8. Returns (error code, description).
fn decode_bytes(bytes: &[u8]) -> Result<String, (i64, String)> {
    let mut encoding: Option<String> = None;
    let mut body = bytes;
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        body = &bytes[3..];
        encoding = Some("utf-8".to_string());
    } else if bytes.starts_with(&[0xFF, 0xFE]) {
        body = &bytes[2..];
        encoding = Some("utf-16le".to_string());
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        body = &bytes[2..];
        encoding = Some("utf-16be".to_string());
    } else if bytes.len() >= 4 && bytes[0] == 0x3C && bytes[1] == 0 && bytes[2] == 0x3F && bytes[3] == 0 {
        encoding = Some("utf-16le".to_string());
    } else if bytes.len() >= 4 && bytes[0] == 0 && bytes[1] == 0x3C && bytes[2] == 0 && bytes[3] == 0x3F {
        encoding = Some("utf-16be".to_string());
    }
    if encoding.is_none() {
        // Sniff encoding="..." inside a leading <?xml ...?>.
        let head: String = bytes
            .iter()
            .take(256)
            .map(|b| *b as char)
            .collect();
        if head.starts_with("<?xml") {
            if let Some(at) = head.find("encoding") {
                let rest = &head[at + 8..];
                if let Some(eq) = rest.find('=') {
                    let rest = rest[eq + 1..].trim_start();
                    if let Some(quote) = rest.chars().next() {
                        if quote == '"' || quote == '\'' {
                            if let Some(end) = rest[1..].find(quote) {
                                encoding = Some(rest[1..1 + end].to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    let name = encoding
        .unwrap_or_else(|| "utf-8".to_string())
        .to_ascii_lowercase();
    match name.as_str() {
        "utf-8" | "utf8" => String::from_utf8(body.to_vec())
            .map_err(|_| (27, "invalid UTF-8 in document".to_string())),
        "utf-16" | "utf-16le" => decode_utf16(body, true),
        "utf-16be" => decode_utf16(body, false),
        "iso-8859-1" | "iso8859-1" | "latin1" => {
            Ok(body.iter().map(|b| *b as char).collect())
        }
        "windows-1252" | "cp1252" => Ok(body.iter().map(|b| cp1252(*b)).collect()),
        "us-ascii" | "ascii" => {
            if body.iter().any(|b| *b > 0x7F) {
                Err((27, "non-ASCII byte in US-ASCII document".to_string()))
            } else {
                Ok(body.iter().map(|b| *b as char).collect())
            }
        }
        other => Err((28, format!("encoding {other} not supported"))),
    }
}

fn decode_utf16(body: &[u8], little: bool) -> Result<String, (i64, String)> {
    if body.len() % 2 != 0 {
        return Err((27, "truncated UTF-16 document".to_string()));
    }
    let units: Vec<u16> = body
        .chunks_exact(2)
        .map(|pair| {
            if little {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            }
        })
        .collect();
    String::from_utf16(&units)
        .map_err(|_| (27, "invalid UTF-16 in document".to_string()))
}

fn cp1252(byte: u8) -> char {
    match byte {
        0x80 => '\u{20AC}',
        0x82 => '\u{201A}',
        0x83 => '\u{0192}',
        0x84 => '\u{201E}',
        0x85 => '\u{2026}',
        0x86 => '\u{2020}',
        0x87 => '\u{2021}',
        0x88 => '\u{02C6}',
        0x89 => '\u{2030}',
        0x8A => '\u{0160}',
        0x8B => '\u{2039}',
        0x8C => '\u{0152}',
        0x8E => '\u{017D}',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201C}',
        0x94 => '\u{201D}',
        0x95 => '\u{2022}',
        0x96 => '\u{2013}',
        0x97 => '\u{2014}',
        0x98 => '\u{02DC}',
        0x99 => '\u{2122}',
        0x9A => '\u{0161}',
        0x9B => '\u{203A}',
        0x9C => '\u{0153}',
        0x9E => '\u{017E}',
        0x9F => '\u{0178}',
        other => other as char,
    }
}

fn is_name_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == ':'
}

fn is_name_char(c: char) -> bool {
    is_name_start(c) || c.is_numeric() || c == '-' || c == '.' || c == '\u{00B7}'
}

fn is_valid_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r')
        || ('\u{20}'..='\u{D7FF}').contains(&c)
        || ('\u{E000}'..='\u{FFFD}').contains(&c)
        || ('\u{10000}'..='\u{10FFFF}').contains(&c)
}

/// Resolve a system identifier against the source URL and
/// apply the external-entity policy. Returns the resolved
/// URL to load, or None when loading is not permitted.
pub fn external_load_url(config: &XmlConfig, system_id: &str) -> Option<String> {
    if !config.resolve_external {
        return None;
    }
    let resolved = resolve_url(config.source_url.as_deref(), system_id);
    if let Some(allowed) = &config.allowed_external_urls {
        if !allowed.iter().any(|url| url == &resolved) {
            return None;
        }
    }
    let scheme = url_scheme(&resolved);
    let permitted = match config.external_policy {
        0 => false,
        1 => matches!(scheme.as_deref(), None | Some("file")),
        2 => {
            let source = config.source_url.as_deref().unwrap_or("");
            origin_of(&resolved) == origin_of(source)
        }
        _ => true,
    };
    if permitted {
        Some(resolved)
    } else {
        None
    }
}

fn url_scheme(url: &str) -> Option<String> {
    let (scheme, _) = url.split_once(':')?;
    if !scheme.is_empty()
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
        && scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
    {
        Some(scheme.to_ascii_lowercase())
    } else {
        None
    }
}

fn origin_of(url: &str) -> String {
    match url_scheme(url) {
        Some(scheme) => {
            let rest = &url[scheme.len() + 1..];
            if let Some(authority) = rest.strip_prefix("//") {
                let host = authority.split('/').next().unwrap_or("");
                format!("{scheme}://{host}")
            } else {
                scheme
            }
        }
        None => "file".to_string(),
    }
}

fn resolve_url(base: Option<&str>, reference: &str) -> String {
    if url_scheme(reference).is_some() || reference.starts_with('/') {
        return normalize_path(reference);
    }
    let Some(base) = base else {
        return normalize_path(reference);
    };
    let directory = match base.rfind('/') {
        Some(at) => &base[..=at],
        None => "",
    };
    normalize_path(&format!("{directory}{reference}"))
}

fn normalize_path(url: &str) -> String {
    let (prefix, path) = match url.find("://") {
        Some(at) => {
            let rest = &url[at + 3..];
            match rest.find('/') {
                Some(slash) => (&url[..at + 3 + slash], &rest[slash..]),
                None => (url, ""),
            }
        }
        None => ("", url),
    };
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("{prefix}/{joined}")
    } else if prefix.is_empty() {
        joined
    } else {
        format!("{prefix}/{joined}")
    }
}

impl<'a> Parser<'a> {
    fn error<T>(&self, code: i64, description: impl Into<String>) -> XResult<T> {
        Err((code, description.into(), self.line, self.column))
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn starts_with(&self, pattern: &str) -> bool {
        let pattern: Vec<char> = pattern.chars().collect();
        self.chars.len() >= self.pos + pattern.len()
            && self.chars[self.pos..self.pos + pattern.len()] == pattern[..]
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(c)
    }

    fn advance(&mut self, count: usize) {
        for _ in 0..count {
            self.bump();
        }
    }

    fn push(&mut self, kind: XmlEventKind, line: i64, column: i64) {
        self.events.push(XmlEvent { kind, line, column });
    }

    fn skip_whitespace(&mut self) -> usize {
        let mut skipped = 0;
        while matches!(self.peek(), Some(' ' | '\t' | '\n')) {
            self.bump();
            skipped += 1;
        }
        skipped
    }

    fn expect(&mut self, pattern: &str, code: i64, what: &str) -> XResult<()> {
        if self.starts_with(pattern) {
            self.advance(pattern.chars().count());
            Ok(())
        } else {
            self.error(code, format!("expected {what}"))
        }
    }

    fn parse_name(&mut self) -> XResult<String> {
        let mut name = String::new();
        match self.peek() {
            Some(c) if is_name_start(c) => {
                name.push(c);
                self.bump();
            }
            _ => return self.error(54, "invalid character in name"),
        }
        while let Some(c) = self.peek() {
            if is_name_char(c) {
                name.push(c);
                self.bump();
            } else {
                break;
            }
        }
        Ok(name)
    }

    /// A quoted literal with no entity expansion (system
    /// and public identifiers).
    fn parse_literal(&mut self) -> XResult<String> {
        let quote = match self.peek() {
            Some(q @ ('"' | '\'')) => q,
            _ => return self.error(29, "literal not started"),
        };
        self.bump();
        let mut value = String::new();
        loop {
            match self.peek() {
                None => return self.error(30, "literal not closed"),
                Some(c) if c == quote => {
                    self.bump();
                    return Ok(value);
                }
                Some(c) => {
                    if !is_valid_xml_char(c) {
                        return self.error(9, "invalid character in literal");
                    }
                    value.push(c);
                    self.bump();
                }
            }
        }
    }

    fn run(&mut self) -> XResult<()> {
        if self.fragment {
            return self.parse_content(true);
        }
        // XML declaration only at the very start.
        if self.starts_with("<?xml")
            && matches!(self.chars.get(self.pos + 5), Some(' ' | '\t' | '\n' | '?'))
        {
            self.parse_xml_declaration()?;
        }
        loop {
            let (line, column) = (self.line, self.column);
            match self.peek() {
                None => {
                    if !self.root_seen {
                        return self.error(4, "empty document");
                    }
                    if !self.stack.is_empty() {
                        return self.error(5, "premature end of document");
                    }
                    return Ok(());
                }
                Some('<') => {
                    if self.starts_with("<!--") {
                        self.parse_comment()?;
                    } else if self.starts_with("<?") {
                        self.parse_pi()?;
                    } else if self.starts_with("<!DOCTYPE") {
                        if self.root_seen || self.doctype_seen {
                            return self.error(3, "DOCTYPE after root element");
                        }
                        self.parse_doctype()?;
                    } else if self.starts_with("</") {
                        if self.stack.is_empty() {
                            return self.error(76, "end tag without start tag");
                        }
                        self.parse_end_tag()?;
                    } else if self.starts_with("<![CDATA[") {
                        if self.stack.is_empty() {
                            return self.error(3, "CDATA section outside root element");
                        }
                        self.parse_cdata()?;
                    } else if self.starts_with("<!") {
                        return self.error(54, "invalid markup declaration");
                    } else {
                        if self.stack.is_empty() && self.root_closed {
                            return self.error(5, "extra content at end of document");
                        }
                        self.parse_start_tag()?;
                    }
                }
                Some(_) => {
                    if self.stack.is_empty() {
                        // Prolog/epilog: whitespace only.
                        let start = self.pos;
                        while matches!(self.peek(), Some(' ' | '\t' | '\n')) {
                            self.bump();
                        }
                        if self.pos == start {
                            if self.root_closed {
                                return self.error(5, "extra content at end of document");
                            }
                            return self.error(3, "character data before root element");
                        }
                    } else {
                        self.parse_character_data(line, column)?;
                    }
                }
            }
        }
    }

    fn parse_content(&mut self, top: bool) -> XResult<()> {
        loop {
            let (line, column) = (self.line, self.column);
            match self.peek() {
                None => {
                    if self.stack.is_empty() {
                        return Ok(());
                    }
                    return self.error(5, "premature end of external entity");
                }
                Some('<') => {
                    if self.starts_with("<!--") {
                        self.parse_comment()?;
                    } else if self.starts_with("<?") {
                        self.parse_pi()?;
                    } else if self.starts_with("</") {
                        if self.stack.is_empty() {
                            return self.error(76, "end tag without start tag");
                        }
                        self.parse_end_tag()?;
                    } else if self.starts_with("<![CDATA[") {
                        self.parse_cdata()?;
                    } else if self.starts_with("<!") {
                        return self.error(54, "invalid markup declaration");
                    } else {
                        self.parse_start_tag()?;
                    }
                }
                Some(_) => {
                    let _ = top;
                    self.parse_character_data(line, column)?;
                }
            }
        }
    }

    fn parse_xml_declaration(&mut self) -> XResult<()> {
        self.advance(5);
        let mut seen: Vec<String> = Vec::new();
        loop {
            let skipped = self.skip_whitespace();
            if self.starts_with("?>") {
                self.advance(2);
                if !seen.iter().any(|s| s == "version") {
                    return self.error(68, "XML declaration without version");
                }
                return Ok(());
            }
            if skipped == 0 {
                return self.error(68, "invalid XML declaration");
            }
            let name = self.parse_name()?;
            if seen.contains(&name) {
                return self.error(68, "duplicate XML declaration attribute");
            }
            // Order: version, encoding, standalone.
            let order = ["version", "encoding", "standalone"];
            let index = order.iter().position(|o| *o == name);
            match index {
                None => return self.error(68, format!("unknown XML declaration {name}")),
                Some(index) => {
                    if seen
                        .iter()
                        .any(|s| order.iter().position(|o| o == s).unwrap_or(0) > index)
                    {
                        return self.error(68, "XML declaration attributes out of order");
                    }
                }
            }
            self.skip_whitespace();
            self.expect("=", 68, "'=' in XML declaration")?;
            self.skip_whitespace();
            let value = self.parse_literal()?;
            match name.as_str() {
                "version" => {
                    if value != "1.0" && value != "1.1" {
                        return self.error(68, format!("unsupported XML version {value}"));
                    }
                }
                "standalone" => {
                    if value != "yes" && value != "no" {
                        return self.error(68, "standalone must be yes or no");
                    }
                }
                _ => {}
            }
            seen.push(name);
        }
    }

    fn parse_comment(&mut self) -> XResult<()> {
        let (line, column) = (self.line, self.column);
        self.advance(4);
        let mut text = String::new();
        loop {
            if self.starts_with("-->") {
                self.advance(3);
                self.push(XmlEventKind::Comment(text), line, column);
                return Ok(());
            }
            match self.peek() {
                None => return self.error(70, "comment not finished"),
                Some('-') if self.chars.get(self.pos + 1) == Some(&'-') => {
                    return self.error(61, "'--' inside comment");
                }
                Some(c) => {
                    if !is_valid_xml_char(c) {
                        return self.error(9, "invalid character in comment");
                    }
                    text.push(c);
                    self.bump();
                }
            }
        }
    }

    fn parse_pi(&mut self) -> XResult<()> {
        let (line, column) = (self.line, self.column);
        self.advance(2);
        let target = self.parse_name()?;
        if target.eq_ignore_ascii_case("xml") {
            return self.error(53, "processing instruction target 'xml' is reserved");
        }
        let mut data = String::new();
        if !self.starts_with("?>") {
            if self.skip_whitespace() == 0 {
                return self.error(53, "invalid processing instruction");
            }
            loop {
                if self.starts_with("?>") {
                    break;
                }
                match self.peek() {
                    None => {
                        return self.error(71, "processing instruction not finished");
                    }
                    Some(c) => {
                        if !is_valid_xml_char(c) {
                            return self.error(9, "invalid character in processing instruction");
                        }
                        data.push(c);
                        self.bump();
                    }
                }
            }
        }
        self.advance(2);
        self.push(
            XmlEventKind::ProcessingInstruction { target, data },
            line,
            column,
        );
        Ok(())
    }

    fn parse_cdata(&mut self) -> XResult<()> {
        let (line, column) = (self.line, self.column);
        self.advance(9);
        let mut text = String::new();
        loop {
            if self.starts_with("]]>") {
                self.advance(3);
                self.push(XmlEventKind::CData(text.into_bytes()), line, column);
                return Ok(());
            }
            match self.peek() {
                None => return self.error(63, "CDATA section not finished"),
                Some(c) => {
                    if !is_valid_xml_char(c) {
                        return self.error(9, "invalid character in CDATA section");
                    }
                    text.push(c);
                    self.bump();
                }
            }
        }
    }

    fn lookup_entity(&self, name: &str) -> Option<Entity> {
        self.entities
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, e)| e.clone())
    }

    /// Expand a reference at '&'. In attribute values the
    /// expansion is literal text; in content an internal
    /// entity's replacement text is parsed as content, and
    /// an external entity becomes a resolve event or an
    /// inline fragment. Returns text for attribute context.
    fn expand_reference(
        &mut self,
        in_attribute: bool,
        depth: usize,
    ) -> XResult<String> {
        let (line, column) = (self.line, self.column);
        self.bump(); // '&'
        if self.peek() == Some('#') {
            self.bump();
            let hex = matches!(self.peek(), Some('x' | 'X'));
            if hex {
                self.bump();
            }
            let mut digits = String::new();
            while let Some(c) = self.peek() {
                if (hex && c.is_ascii_hexdigit()) || (!hex && c.is_ascii_digit()) {
                    digits.push(c);
                    self.bump();
                } else {
                    break;
                }
            }
            if digits.is_empty() {
                return self.error(
                    if hex { 6 } else { 7 },
                    "invalid character reference",
                );
            }
            if self.peek() != Some(';') {
                return self.error(8, "character reference missing ';'");
            }
            self.bump();
            let value = u32::from_str_radix(&digits, if hex { 16 } else { 10 })
                .map_err(|_| (8, "character reference out of range".to_string(), line, column))?;
            let c = char::from_u32(value)
                .filter(|c| is_valid_xml_char(*c))
                .ok_or_else(|| {
                    (8, "character reference to invalid character".to_string(), line, column)
                })?;
            return Ok(c.to_string());
        }
        let name = match self.parse_name() {
            Ok(name) => name,
            Err(_) => return self.error(18, "entity reference without name"),
        };
        if self.peek() != Some(';') {
            return self.error(19, "entity reference missing ';'");
        }
        self.bump();
        let predefined = match name.as_str() {
            "amp" => Some("&"),
            "lt" => Some("<"),
            "gt" => Some(">"),
            "quot" => Some("\""),
            "apos" => Some("'"),
            _ => None,
        };
        if let Some(text) = predefined {
            return Ok(text.to_string());
        }
        match self.lookup_entity(&name) {
            None => self.error(23, format!("undefined entity '{name}'")),
            Some(Entity::Unparsed { .. }) => {
                self.error(24, format!("unparsed entity '{name}' in content"))
            }
            Some(Entity::Internal(value)) => {
                if depth > 40 || self.expansion + value.len() > MAX_EXPANSION {
                    return self.error(25, "entity expansion limit exceeded");
                }
                self.expansion += value.len();
                if in_attribute {
                    // Entity value already had references
                    // expanded at declaration time except
                    // character references, which the
                    // declaration parser kept literal.
                    self.expand_attribute_text(&value, depth + 1)
                } else {
                    self.parse_entity_content(&value, line, column)?;
                    Ok(String::new())
                }
            }
            Some(Entity::External { system_id, .. }) => {
                if in_attribute {
                    return self.error(25, "external entity in attribute value");
                }
                if !self.config.resolve_external {
                    // Skipped external entity.
                    return Ok(String::new());
                }
                if self.config.delegate_present {
                    self.push(
                        XmlEventKind::ResolveExternalEntity {
                            name: name.clone(),
                            system_id: system_id.clone(),
                        },
                        line,
                        column,
                    );
                    return Ok(String::new());
                }
                match external_load_url(self.config, &system_id)
                    .and_then(|url| (self.loader)(&url))
                {
                    Some(bytes) => {
                        let outcome = parse_fragment(&bytes, self.config, self.loader);
                        self.events.extend(outcome.events);
                        match outcome.error {
                            Some(error) => Err(error),
                            None => Ok(String::new()),
                        }
                    }
                    None => self.error(
                        1,
                        format!("failed to load external entity '{name}'"),
                    ),
                }
            }
        }
    }

    fn expand_attribute_text(&mut self, value: &str, depth: usize) -> XResult<String> {
        if !value.contains('&') {
            return Ok(value.to_string());
        }
        // Re-run reference expansion over the stored value
        // by swapping the input stream.
        let saved_chars = std::mem::replace(&mut self.chars, value.chars().collect());
        let saved_pos = self.pos;
        let saved_line = self.line;
        let saved_column = self.column;
        self.pos = 0;
        let mut out = String::new();
        let mut result = Ok(());
        while let Some(c) = self.peek() {
            if c == '&' {
                match self.expand_reference(true, depth) {
                    Ok(text) => out.push_str(&text),
                    Err(error) => {
                        result = Err(error);
                        break;
                    }
                }
            } else {
                out.push(c);
                self.bump();
            }
        }
        self.chars = saved_chars;
        self.pos = saved_pos;
        self.line = saved_line;
        self.column = saved_column;
        result.map(|_| out)
    }

    /// Parse an internal entity's replacement text as
    /// content in place, sharing the open-element stack.
    fn parse_entity_content(
        &mut self,
        value: &str,
        line: i64,
        column: i64,
    ) -> XResult<()> {
        let saved_chars = std::mem::replace(&mut self.chars, value.chars().collect());
        let saved_pos = self.pos;
        let saved_line = self.line;
        let saved_column = self.column;
        self.pos = 0;
        self.line = line;
        self.column = column;
        let depth = self.stack.len();
        let mut result = Ok(());
        loop {
            let (l, c) = (self.line, self.column);
            match self.peek() {
                None => break,
                Some('<') => {
                    let step = if self.starts_with("<!--") {
                        self.parse_comment()
                    } else if self.starts_with("<?") {
                        self.parse_pi()
                    } else if self.starts_with("</") {
                        if self.stack.len() > depth {
                            self.parse_end_tag()
                        } else {
                            self.error(76, "entity content closes an outer element")
                        }
                    } else if self.starts_with("<![CDATA[") {
                        self.parse_cdata()
                    } else if self.starts_with("<!") {
                        self.error(54, "invalid markup in entity content")
                    } else {
                        self.parse_start_tag()
                    };
                    if let Err(error) = step {
                        result = Err(error);
                        break;
                    }
                }
                Some(_) => {
                    if let Err(error) = self.parse_character_data(l, c) {
                        result = Err(error);
                        break;
                    }
                }
            }
        }
        if result.is_ok() && self.stack.len() != depth {
            result = Err((
                77,
                "entity content leaves an element open".to_string(),
                line,
                column,
            ));
        }
        self.chars = saved_chars;
        self.pos = saved_pos;
        self.line = saved_line;
        self.column = saved_column;
        result
    }

    fn parse_character_data(&mut self, line: i64, column: i64) -> XResult<()> {
        let mut text = String::new();
        loop {
            match self.peek() {
                None | Some('<') => break,
                Some('&') => {
                    let before = self.events.len();
                    let expanded = self.expand_reference(false, 0)?;
                    if self.events.len() != before {
                        // Entity content produced its own
                        // events; flush text before them by
                        // inserting ahead of those events.
                        if !text.is_empty() {
                            let kind = self.character_kind(std::mem::take(&mut text));
                            self.events.insert(
                                before,
                                XmlEvent { kind, line, column },
                            );
                        }
                    } else {
                        text.push_str(&expanded);
                    }
                }
                Some(c) => {
                    if self.starts_with("]]>") {
                        return self.error(9, "']]>' in character data");
                    }
                    if !is_valid_xml_char(c) {
                        return self.error(9, "invalid character in content");
                    }
                    text.push(c);
                    self.bump();
                }
            }
        }
        if !text.is_empty() {
            let kind = self.character_kind(text);
            self.push(kind, line, column);
        }
        Ok(())
    }

    fn character_kind(&self, text: String) -> XmlEventKind {
        let element_only = self
            .stack
            .last()
            .map(|open| open.element_only)
            .unwrap_or(false);
        if element_only && text.chars().all(|c| matches!(c, ' ' | '\t' | '\n')) {
            XmlEventKind::IgnorableWhitespace(text)
        } else {
            XmlEventKind::Characters(text)
        }
    }

    fn namespace_bindings_in_scope(&self) -> Vec<(String, String)> {
        let mut bindings: Vec<(String, String)> = vec![
            ("xml".to_string(), XML_NS.to_string()),
            ("xmlns".to_string(), XMLNS_NS.to_string()),
        ];
        for open in &self.stack {
            for (prefix, uri) in &open.bindings {
                bindings.retain(|(p, _)| p != prefix);
                bindings.push((prefix.clone(), uri.clone()));
            }
        }
        bindings
    }

    fn parse_start_tag(&mut self) -> XResult<()> {
        let (line, column) = (self.line, self.column);
        self.bump(); // '<'
        let qualified = self.parse_name()?;
        let mut raw_attributes: Vec<(String, String)> = Vec::new();
        let self_closing = loop {
            let skipped = self.skip_whitespace();
            match self.peek() {
                Some('>') => {
                    self.bump();
                    break false;
                }
                Some('/') => {
                    self.bump();
                    self.expect(">", 77, "'>' after '/' in start tag")?;
                    break true;
                }
                None => return self.error(77, "unfinished start tag"),
                Some(_) => {
                    if skipped == 0 {
                        return self.error(54, "attributes must be separated by whitespace");
                    }
                    let attr_name = self.parse_name()?;
                    if raw_attributes.iter().any(|(n, _)| *n == attr_name) {
                        return self.error(38, format!("attribute '{attr_name}' redefined"));
                    }
                    self.skip_whitespace();
                    self.expect("=", 37, "'=' after attribute name")?;
                    self.skip_whitespace();
                    let value = self.parse_attribute_value()?;
                    raw_attributes.push((attr_name, value));
                }
            }
        };
        // DTD default attributes.
        for default in self.attr_defaults.clone() {
            if default.element == qualified
                && !raw_attributes.iter().any(|(n, _)| *n == default.name)
            {
                if let Some(value) = &default.value {
                    let value = self.expand_attribute_text(value, 0)?;
                    raw_attributes.push((default.name.clone(), value));
                }
            }
        }
        // Namespace declarations on this element.
        let mut bindings: Vec<(String, String)> = Vec::new();
        for (name, value) in &raw_attributes {
            if name == "xmlns" {
                bindings.push((String::new(), value.clone()));
            } else if let Some(prefix) = name.strip_prefix("xmlns:") {
                if prefix.is_empty() || prefix.contains(':') {
                    return self.error(31, "invalid namespace declaration");
                }
                if value.is_empty() {
                    return self.error(31, "namespace prefix bound to empty URI");
                }
                if prefix == "xmlns" && value != XMLNS_NS {
                    return self.error(31, "prefix 'xmlns' must not be rebound");
                }
                if prefix == "xml" && value != XML_NS {
                    return self.error(31, "prefix 'xml' must not be rebound");
                }
                bindings.push((prefix.to_string(), value.clone()));
            }
        }
        let (name, namespace_uri, qualified_name, attributes) =
            if self.config.process_namespaces {
                let mut in_scope = self.namespace_bindings_in_scope();
                for (prefix, uri) in &bindings {
                    in_scope.retain(|(p, _)| p != prefix);
                    in_scope.push((prefix.clone(), uri.clone()));
                }
                let lookup = |prefix: &str| -> Option<String> {
                    in_scope
                        .iter()
                        .find(|(p, _)| p == prefix)
                        .map(|(_, uri)| uri.clone())
                        .filter(|uri| !uri.is_empty())
                };
                let (local, uri) = match qualified.split_once(':') {
                    Some((prefix, local)) => {
                        if local.is_empty() || local.contains(':') {
                            return self.error(31, "invalid qualified name");
                        }
                        match lookup(prefix) {
                            Some(uri) => (local.to_string(), Some(uri)),
                            None => {
                                return self.error(
                                    31,
                                    format!("unbound namespace prefix '{prefix}'"),
                                );
                            }
                        }
                    }
                    None => (qualified.clone(), lookup("")),
                };
                let mut attributes: Vec<(String, String)> = Vec::new();
                let mut expanded_seen: Vec<(Option<String>, String)> = Vec::new();
                for (attr_name, value) in &raw_attributes {
                    if attr_name == "xmlns" || attr_name.starts_with("xmlns:") {
                        continue;
                    }
                    let (attr_local, attr_uri) = match attr_name.split_once(':') {
                        Some((prefix, local)) => {
                            if local.is_empty() || local.contains(':') {
                                return self.error(31, "invalid qualified attribute name");
                            }
                            match lookup(prefix) {
                                Some(uri) => (local.to_string(), Some(uri)),
                                None => {
                                    return self.error(
                                        31,
                                        format!("unbound namespace prefix '{prefix}'"),
                                    );
                                }
                            }
                        }
                        None => (attr_name.clone(), None),
                    };
                    let expanded = (attr_uri, attr_local);
                    if expanded_seen.contains(&expanded) {
                        return self.error(38, "attribute redefined in namespace");
                    }
                    expanded_seen.push(expanded);
                    attributes.push((attr_name.clone(), value.clone()));
                }
                (local, uri, Some(qualified.clone()), attributes)
            } else {
                (qualified.clone(), None, None, raw_attributes)
            };
        if self.config.report_prefixes {
            for (prefix, uri) in &bindings {
                self.push(
                    XmlEventKind::StartMappingPrefix {
                        prefix: prefix.clone(),
                        uri: uri.clone(),
                    },
                    line,
                    column,
                );
            }
        }
        self.push(
            XmlEventKind::StartElement {
                name: name.clone(),
                namespace_uri: namespace_uri.clone(),
                qualified_name: qualified_name.clone(),
                attributes,
            },
            line,
            column,
        );
        if !self.fragment && self.stack.is_empty() {
            self.root_seen = true;
        }
        let element_only = self
            .element_models
            .iter()
            .find(|(n, _)| *n == qualified)
            .map(|(_, model)| {
                let model = model.trim();
                model != "ANY"
                    && model != "EMPTY"
                    && !model.contains("#PCDATA")
            })
            .unwrap_or(false);
        let open = OpenElement {
            qualified: qualified.clone(),
            name,
            namespace_uri,
            qualified_name,
            bindings,
            element_only,
        };
        if self_closing {
            self.emit_end(&open, line, column);
            if !self.fragment && self.stack.is_empty() {
                self.root_closed = true;
            }
        } else {
            self.stack.push(open);
        }
        Ok(())
    }

    fn emit_end(&mut self, open: &OpenElement, line: i64, column: i64) {
        self.push(
            XmlEventKind::EndElement {
                name: open.name.clone(),
                namespace_uri: open.namespace_uri.clone(),
                qualified_name: open.qualified_name.clone(),
            },
            line,
            column,
        );
        if self.config.report_prefixes {
            for (prefix, _) in open.bindings.iter().rev() {
                self.push(
                    XmlEventKind::EndMappingPrefix {
                        prefix: prefix.clone(),
                    },
                    line,
                    column,
                );
            }
        }
    }

    fn parse_end_tag(&mut self) -> XResult<()> {
        let (line, column) = (self.line, self.column);
        self.advance(2); // '</'
        let qualified = self.parse_name()?;
        self.skip_whitespace();
        self.expect(">", 55, "'>' in end tag")?;
        let open = match self.stack.pop() {
            Some(open) => open,
            None => return self.error(76, "end tag without start tag"),
        };
        if open.qualified != qualified {
            return Err((
                76,
                format!(
                    "tag name mismatch: expected '{}', found '{qualified}'",
                    open.qualified
                ),
                line,
                column,
            ));
        }
        self.emit_end(&open, line, column);
        if !self.fragment && self.stack.is_empty() {
            self.root_closed = true;
        }
        Ok(())
    }

    fn parse_attribute_value(&mut self) -> XResult<String> {
        let quote = match self.peek() {
            Some(q @ ('"' | '\'')) => q,
            _ => return self.error(35, "attribute value not started"),
        };
        self.bump();
        let mut value = String::new();
        loop {
            match self.peek() {
                None => return self.error(36, "attribute value not finished"),
                Some(c) if c == quote => {
                    self.bump();
                    return Ok(value);
                }
                Some('<') => {
                    return self.error(34, "'<' in attribute value");
                }
                Some('&') => {
                    let expanded = self.expand_reference(true, 0)?;
                    value.push_str(&expanded);
                }
                Some(c) => {
                    if !is_valid_xml_char(c) {
                        return self.error(9, "invalid character in attribute value");
                    }
                    // Literal whitespace normalizes to space.
                    value.push(if matches!(c, '\t' | '\n') { ' ' } else { c });
                    self.bump();
                }
            }
        }
    }

    fn parse_doctype(&mut self) -> XResult<()> {
        self.advance(9); // '<!DOCTYPE'
        if self.skip_whitespace() == 0 {
            return self.error(54, "invalid DOCTYPE declaration");
        }
        let _root_name = self.parse_name()?;
        self.skip_whitespace();
        let mut external: Option<(Option<String>, String)> = None;
        if self.starts_with("PUBLIC") {
            self.advance(6);
            self.skip_whitespace();
            let public = self.parse_literal()?;
            self.skip_whitespace();
            let system = self.parse_literal()?;
            external = Some((Some(public), system));
        } else if self.starts_with("SYSTEM") {
            self.advance(6);
            self.skip_whitespace();
            let system = self.parse_literal()?;
            external = Some((None, system));
        }
        if let Some((public, system)) = &external {
            self.public_id = public.clone();
            self.system_id = Some(system.clone());
        }
        self.skip_whitespace();
        if self.peek() == Some('[') {
            self.bump();
            self.parse_dtd_subset(false)?;
            self.skip_whitespace();
            self.expect("]", 77, "']' closing internal subset")?;
            self.skip_whitespace();
        }
        self.expect(">", 77, "'>' closing DOCTYPE")?;
        self.doctype_seen = true;
        // External DTD subset: declarations only, loaded
        // when policy permits; failure is not fatal.
        if let Some((_, system)) = external {
            if let Some(bytes) =
                external_load_url(self.config, &system).and_then(|url| (self.loader)(&url))
            {
                if let Ok(text) = decode_bytes(&bytes) {
                    let text = text.replace("\r\n", "\n").replace('\r', "\n");
                    // Strip an optional text declaration.
                    let text = match text.strip_prefix("<?xml") {
                        Some(rest) => match rest.find("?>") {
                            Some(end) => rest[end + 2..].to_string(),
                            None => text.clone(),
                        },
                        None => text,
                    };
                    let saved_chars =
                        std::mem::replace(&mut self.chars, text.chars().collect());
                    let saved_pos = self.pos;
                    let saved_line = self.line;
                    let saved_column = self.column;
                    self.pos = 0;
                    let result = self.parse_dtd_subset(true);
                    self.chars = saved_chars;
                    self.pos = saved_pos;
                    self.line = saved_line;
                    self.column = saved_column;
                    result?;
                }
            }
        }
        Ok(())
    }

    /// Declarations until ']' (internal) or end of input
    /// (external subset).
    fn parse_dtd_subset(&mut self, external: bool) -> XResult<()> {
        loop {
            self.skip_whitespace();
            match self.peek() {
                None => {
                    if external {
                        return Ok(());
                    }
                    return self.error(77, "unfinished internal subset");
                }
                Some(']') if !external => return Ok(()),
                Some('%') => {
                    // Parameter-entity reference: expand
                    // internal ones in place.
                    let (line, column) = (self.line, self.column);
                    self.bump();
                    let name = self.parse_name()?;
                    self.expect(";", 19, "';' after parameter entity reference")?;
                    let entity = self
                        .param_entities
                        .iter()
                        .find(|(n, _)| *n == name)
                        .map(|(_, e)| e.clone());
                    match entity {
                        Some(Entity::Internal(value)) => {
                            if self.expansion + value.len() > MAX_EXPANSION {
                                return self.error(25, "entity expansion limit exceeded");
                            }
                            self.expansion += value.len();
                            let saved_chars = std::mem::replace(
                                &mut self.chars,
                                value.chars().collect(),
                            );
                            let saved_pos = self.pos;
                            self.pos = 0;
                            let result = self.parse_dtd_subset(true);
                            self.chars = saved_chars;
                            self.pos = saved_pos;
                            result?;
                        }
                        Some(Entity::External { system_id, .. }) => {
                            if let Some(bytes) = external_load_url(self.config, &system_id)
                                .and_then(|url| (self.loader)(&url))
                            {
                                if let Ok(text) = decode_bytes(&bytes) {
                                    let saved_chars = std::mem::replace(
                                        &mut self.chars,
                                        text.chars().collect(),
                                    );
                                    let saved_pos = self.pos;
                                    self.pos = 0;
                                    let result = self.parse_dtd_subset(true);
                                    self.chars = saved_chars;
                                    self.pos = saved_pos;
                                    result?;
                                }
                            }
                        }
                        _ => {
                            return Err((
                                23,
                                format!("undefined parameter entity '{name}'"),
                                line,
                                column,
                            ));
                        }
                    }
                }
                Some('<') => {
                    if self.starts_with("<!--") {
                        self.parse_comment()?;
                    } else if self.starts_with("<?") {
                        self.parse_pi()?;
                    } else if self.starts_with("<![") {
                        // Conditional section, external
                        // subset only.
                        if !external {
                            return self.error(
                                54,
                                "conditional section in internal subset",
                            );
                        }
                        self.advance(3);
                        self.skip_whitespace();
                        let keyword = self.parse_name()?;
                        self.skip_whitespace();
                        self.expect("[", 54, "'[' in conditional section")?;
                        if keyword == "INCLUDE" {
                            // Parse declarations until ']]>'.
                            loop {
                                self.skip_whitespace();
                                if self.starts_with("]]>") {
                                    self.advance(3);
                                    break;
                                }
                                if self.peek().is_none() {
                                    return self.error(77, "unfinished conditional section");
                                }
                                self.parse_dtd_declaration()?;
                            }
                        } else if keyword == "IGNORE" {
                            let mut depth = 1usize;
                            while depth > 0 {
                                if self.starts_with("<![") {
                                    depth += 1;
                                    self.advance(3);
                                } else if self.starts_with("]]>") {
                                    depth -= 1;
                                    self.advance(3);
                                } else if self.peek().is_none() {
                                    return self.error(77, "unfinished conditional section");
                                } else {
                                    self.bump();
                                }
                            }
                        } else {
                            return self.error(54, "invalid conditional section");
                        }
                    } else {
                        self.parse_dtd_declaration()?;
                    }
                }
                Some(_) => return self.error(54, "invalid content in DTD subset"),
            }
        }
    }

    fn parse_dtd_declaration(&mut self) -> XResult<()> {
        let (line, column) = (self.line, self.column);
        if self.starts_with("<!ELEMENT") {
            self.advance(9);
            self.skip_whitespace();
            let name = self.parse_name()?;
            self.skip_whitespace();
            let model = self.read_until_gt()?;
            let model = model.split_whitespace().collect::<Vec<_>>().join(" ");
            if !self.element_models.iter().any(|(n, _)| *n == name) {
                self.element_models.push((name.clone(), model.clone()));
            }
            self.push(
                XmlEventKind::FoundElementDeclaration { name, model },
                line,
                column,
            );
            Ok(())
        } else if self.starts_with("<!ATTLIST") {
            self.advance(9);
            self.skip_whitespace();
            let element = self.parse_name()?;
            loop {
                let skipped = self.skip_whitespace();
                match self.peek() {
                    Some('>') => {
                        self.bump();
                        return Ok(());
                    }
                    None => return self.error(74, "attribute list not finished"),
                    Some(_) => {
                        if skipped == 0 {
                            return self.error(73, "invalid attribute list declaration");
                        }
                        let name = self.parse_name()?;
                        self.skip_whitespace();
                        let attribute_type = self.parse_attribute_type()?;
                        self.skip_whitespace();
                        let (default_value, fixed) = if self.starts_with("#REQUIRED") {
                            self.advance(9);
                            (None, false)
                        } else if self.starts_with("#IMPLIED") {
                            self.advance(8);
                            (None, false)
                        } else if self.starts_with("#FIXED") {
                            self.advance(6);
                            self.skip_whitespace();
                            (Some(self.parse_entity_value()?), true)
                        } else {
                            (Some(self.parse_entity_value()?), false)
                        };
                        if !self
                            .attr_defaults
                            .iter()
                            .any(|d| d.element == element && d.name == name)
                        {
                            self.attr_defaults.push(AttrDefault {
                                element: element.clone(),
                                name: name.clone(),
                                value: default_value.clone(),
                                fixed,
                            });
                        }
                        let _ = fixed;
                        self.push(
                            XmlEventKind::FoundAttributeDeclaration {
                                name,
                                element: element.clone(),
                                attribute_type,
                                default_value,
                            },
                            line,
                            column,
                        );
                    }
                }
            }
        } else if self.starts_with("<!ENTITY") {
            self.advance(8);
            self.skip_whitespace();
            let parameter = if self.peek() == Some('%') {
                self.bump();
                self.skip_whitespace();
                true
            } else {
                false
            };
            let name = self.parse_name()?;
            self.skip_whitespace();
            if matches!(self.peek(), Some('"' | '\'')) {
                let value = self.parse_entity_value()?;
                self.skip_whitespace();
                self.expect(">", 77, "'>' closing entity declaration")?;
                self.register_entity(parameter, &name, Entity::Internal(value.clone()));
                if !parameter {
                    self.push(
                        XmlEventKind::FoundInternalEntity { name, value },
                        line,
                        column,
                    );
                }
                return Ok(());
            }
            let (public_id, system_id) = if self.starts_with("PUBLIC") {
                self.advance(6);
                self.skip_whitespace();
                let public = self.parse_literal()?;
                self.skip_whitespace();
                let system = self.parse_literal()?;
                (Some(public), system)
            } else if self.starts_with("SYSTEM") {
                self.advance(6);
                self.skip_whitespace();
                (None, self.parse_literal()?)
            } else {
                return self.error(32, "invalid entity declaration");
            };
            self.skip_whitespace();
            if self.starts_with("NDATA") {
                self.advance(5);
                self.skip_whitespace();
                let notation = self.parse_name()?;
                self.skip_whitespace();
                self.expect(">", 77, "'>' closing entity declaration")?;
                self.register_entity(
                    parameter,
                    &name,
                    Entity::Unparsed {
                        system_id: system_id.clone(),
                        notation: notation.clone(),
                    },
                );
                if !parameter {
                    self.push(
                        XmlEventKind::FoundUnparsedEntity {
                            name,
                            public_id,
                            system_id,
                            notation,
                        },
                        line,
                        column,
                    );
                }
                return Ok(());
            }
            self.expect(">", 77, "'>' closing entity declaration")?;
            self.register_entity(
                parameter,
                &name,
                Entity::External {
                    public_id: public_id.clone(),
                    system_id: system_id.clone(),
                },
            );
            if !parameter {
                self.push(
                    XmlEventKind::FoundExternalEntity {
                        name,
                        public_id,
                        system_id,
                    },
                    line,
                    column,
                );
            }
            Ok(())
        } else if self.starts_with("<!NOTATION") {
            self.advance(10);
            self.skip_whitespace();
            let name = self.parse_name()?;
            self.skip_whitespace();
            let (public_id, system_id) = if self.starts_with("PUBLIC") {
                self.advance(6);
                self.skip_whitespace();
                let public = self.parse_literal()?;
                self.skip_whitespace();
                let system = if matches!(self.peek(), Some('"' | '\'')) {
                    Some(self.parse_literal()?)
                } else {
                    None
                };
                (Some(public), system)
            } else if self.starts_with("SYSTEM") {
                self.advance(6);
                self.skip_whitespace();
                (None, Some(self.parse_literal()?))
            } else {
                return self.error(72, "invalid notation declaration");
            };
            self.skip_whitespace();
            self.expect(">", 77, "'>' closing notation declaration")?;
            self.push(
                XmlEventKind::FoundNotation {
                    name,
                    public_id,
                    system_id,
                },
                line,
                column,
            );
            Ok(())
        } else {
            self.error(54, "invalid markup declaration in DTD")
        }
    }

    fn register_entity(&mut self, parameter: bool, name: &str, entity: Entity) {
        let table = if parameter {
            &mut self.param_entities
        } else {
            &mut self.entities
        };
        // The first declaration wins.
        if !table.iter().any(|(n, _)| n == name) {
            table.push((name.to_string(), entity));
        }
    }

    fn parse_attribute_type(&mut self) -> XResult<String> {
        if self.peek() == Some('(') {
            // Enumerated type: read through ')'.
            let mut text = String::new();
            let mut depth = 0usize;
            loop {
                match self.peek() {
                    None => return self.error(74, "attribute type not finished"),
                    Some(c) => {
                        text.push(c);
                        self.bump();
                        if c == '(' {
                            depth += 1;
                        } else if c == ')' {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                    }
                }
            }
            return Ok(text.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        let name = self.parse_name()?;
        if name == "NOTATION" {
            self.skip_whitespace();
            let rest = self.parse_attribute_type()?;
            return Ok(format!("NOTATION {rest}"));
        }
        Ok(name)
    }

    /// An entity value or attribute default literal:
    /// character references and parameter-entity references
    /// expand now, general entity references stay literal
    /// for expansion at use.
    fn parse_entity_value(&mut self) -> XResult<String> {
        let quote = match self.peek() {
            Some(q @ ('"' | '\'')) => q,
            _ => return self.error(29, "entity value not started"),
        };
        self.bump();
        let mut value = String::new();
        loop {
            match self.peek() {
                None => return self.error(30, "entity value not closed"),
                Some(c) if c == quote => {
                    self.bump();
                    return Ok(value);
                }
                Some('%') => {
                    self.bump();
                    let name = self.parse_name()?;
                    self.expect(";", 19, "';' after parameter entity reference")?;
                    match self
                        .param_entities
                        .iter()
                        .find(|(n, _)| *n == name)
                        .map(|(_, e)| e.clone())
                    {
                        Some(Entity::Internal(text)) => value.push_str(&text),
                        _ => {
                            return self.error(
                                23,
                                format!("undefined parameter entity '{name}'"),
                            );
                        }
                    }
                }
                Some('&') => {
                    // Character references expand; general
                    // references are bypassed (kept literal).
                    if self.chars.get(self.pos + 1) == Some(&'#') {
                        let expanded = self.expand_reference(true, 0)?;
                        value.push_str(&expanded);
                    } else {
                        value.push('&');
                        self.bump();
                        let name = self.parse_name()?;
                        self.expect(";", 19, "';' after entity reference")?;
                        value.push_str(&name);
                        value.push(';');
                    }
                }
                Some(c) => {
                    if !is_valid_xml_char(c) {
                        return self.error(9, "invalid character in entity value");
                    }
                    value.push(c);
                    self.bump();
                }
            }
        }
    }

    /// Raw text through the closing '>', respecting quoted
    /// literals and parenthesized groups (content models).
    fn read_until_gt(&mut self) -> XResult<String> {
        let mut text = String::new();
        let mut depth = 0usize;
        loop {
            match self.peek() {
                None => return self.error(77, "declaration not finished"),
                Some('>') if depth == 0 => {
                    self.bump();
                    return Ok(text);
                }
                Some(c) => {
                    if c == '(' {
                        depth += 1;
                    } else if c == ')' && depth > 0 {
                        depth -= 1;
                    }
                    text.push(c);
                    self.bump();
                }
            }
        }
    }
}
