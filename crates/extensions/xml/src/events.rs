//! Turn complete XML tokens into PHP SAX events.
//!
//! ```php
//! xml_set_element_handler($parser, $start, $end);
//! xml_parse($parser, '<root>');
//! xml_parse($parser, '<item/></root>', true);
//! ```

use std::collections::HashMap;

use phera_ext_dom::tree::DtdEntry;
use phera_ext_dom::xml::EntityResolver;
use phera_extension_api::Value;
use quick_xml::Reader;
use quick_xml::events::Event;

use crate::options::{Codec, Options};

mod doctype;
mod elements;
mod fallback;

// Dense callback slots, in PHP's handler destruction order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Handler {
    Start,
    End,
    Text,
    Pi,
    Default,
    Unparsed,
    Notation,
    External,
    Namespace,
    NamespaceEnd,
}

pub type Handlers = [Option<Value>; Handler::NamespaceEnd as usize + 1];

impl Handler {
    const fn bit(self) -> u16 {
        1 << self as usize
    }
}

/// Handlers cannot change within a parse call. A new chunk can have different
/// handlers, even when it closes an element opened in an earlier chunk.
pub struct Events {
    wanted: u16,
    pub pending: Vec<Emission>,
}

impl Events {
    pub fn new(handlers: &Handlers, structure: bool) -> Self {
        const { assert!((Handler::NamespaceEnd as usize) < u16::BITS as usize) };
        let mut wanted = 0;
        for (index, handler) in handlers.iter().enumerate() {
            if handler.is_some() {
                wanted |= 1 << index;
            }
        }
        let fallback = handlers[Handler::Default as usize].is_some();
        if fallback || structure {
            wanted |= Handler::Start.bit() | Handler::End.bit() | Handler::Text.bit();
        }
        if fallback {
            wanted |= Handler::Pi.bit();
        }
        Self {
            wanted,
            pending: Vec::new(),
        }
    }

    fn wants(&self, handler: Handler) -> bool {
        self.wanted & handler.bit() != 0
    }

    fn emit(
        &mut self,
        handler: Handler,
        data: impl IntoIterator<Item = Value>,
        position: Position,
    ) {
        // Leave the parser slot empty until dispatch. The same allocation then
        // moves into Context::call, with no object reference held by queued events.
        let data = data.into_iter();
        let mut arguments = Vec::with_capacity(data.size_hint().0 + 1);
        arguments.push(Value::Null);
        arguments.extend(data);
        self.pending.push(Emission {
            handler,
            arguments,
            position,
            fallback: None,
        });
    }
}

pub struct Emission {
    pub handler: Handler,
    pub arguments: Vec<Value>,
    pub position: Position,
    pub fallback: Option<Value>,
}

impl Emission {
    pub fn data(&self) -> &[Value] {
        &self.arguments[1..]
    }
}

#[derive(Clone, Copy)]
pub struct Position {
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}

impl Default for Position {
    fn default() -> Self {
        Self {
            offset: 0,
            line: 1,
            column: 1,
        }
    }
}

impl Position {
    fn walked(mut self, bytes: &[u8]) -> Self {
        self.offset += bytes.len();
        for &byte in bytes {
            if byte == b'\n' {
                self.line += 1;
                self.column = 1;
            } else if byte & 0xc0 != 0x80 {
                self.column += 1;
            }
        }
        self
    }
}

#[derive(Clone)]
struct Open {
    qualified: String,
    namespaces: Vec<(String, Option<String>)>,
}

#[derive(Clone)]
pub struct Parser {
    pub options: Options,
    pub error: i64,
    pub position: Position,
    cursor: Position,
    consumed: usize,
    elements: Vec<Open>,
    namespaces: HashMap<String, String>,
    namespace_separator: Option<String>,
    entities: EntityResolver,
    external: HashMap<String, DtdEntry>,
    attribute_defaults: HashMap<String, Vec<(String, String)>>,
    bom: bool,
    root: bool,
    finished: bool,
}

impl Parser {
    pub fn new(source: Option<Codec>, separator: Option<String>) -> Self {
        Self {
            options: Options::new(source),
            error: 0,
            position: Position::default(),
            cursor: Position::default(),
            consumed: 0,
            elements: Vec::new(),
            namespaces: HashMap::from([(
                "xml".to_owned(),
                "http://www.w3.org/XML/1998/namespace".to_owned(),
            )]),
            namespace_separator: separator,
            entities: EntityResolver::default(),
            external: HashMap::new(),
            attribute_defaults: HashMap::new(),
            bom: false,
            root: false,
            finished: false,
        }
    }

    pub fn append(&mut self, input: &mut Vec<u8>, bytes: &[u8]) -> bool {
        if self.finished {
            if self.error == 0 {
                self.error = 5;
            }
            return false;
        }
        if matches!(self.options.source, Some(Codec::Latin1)) {
            input.extend(latin1(bytes));
        } else {
            input.extend_from_slice(bytes);
        }
        true
    }

    pub fn next(
        &mut self,
        input: &mut Vec<u8>,
        final_chunk: bool,
        events: &mut Events,
    ) -> Option<Result<(), i64>> {
        if self.finished {
            return None;
        }
        const UTF8_BOM: &[u8] = b"\xef\xbb\xbf";
        if self.cursor.offset == 0 {
            if input.starts_with(UTF8_BOM) {
                self.consumed += UTF8_BOM.len();
                self.cursor.offset += UTF8_BOM.len();
                self.bom = true;
            } else if !final_chunk && UTF8_BOM.starts_with(input) {
                return None;
            }
        }
        let remaining = &input[self.consumed..];
        if remaining.is_empty() {
            if !final_chunk {
                return None;
            }
            self.finished = true;
            if !self.elements.is_empty() || !self.root {
                self.error = if self.root { 77 } else { 4 };
                return Some(Err(self.error));
            }
            return None;
        }
        let mut reader = Reader::from_reader(remaining);
        let config = reader.config_mut();
        config.check_end_names = false;
        config.allow_unmatched_ends = true;
        config.check_comments = true;
        let event = reader.read_event();
        let length = reader.buffer_position() as usize;
        if !final_chunk
            && (event.is_err() || matches!(&event, Ok(Event::Text(_)) if length == remaining.len()))
        {
            return None;
        }
        if length == 0 {
            if !final_chunk {
                return None;
            }
            self.finished = true;
            self.error = 9;
            return Some(Err(self.error));
        }
        let raw = remaining.get(..length).unwrap_or_default();
        let location = self.cursor;
        self.consumed += length;
        self.cursor = self.cursor.walked(raw);
        self.position = self.cursor;
        let detect_encoding = self.options.source.is_none();
        let result = match event {
            _ if matches!(self.options.source, Some(Codec::Ascii)) && !raw.is_ascii() => Err(9),
            Ok(event) => self.handle(event, raw, location, events),
            Err(error) => Err(match error {
                quick_xml::Error::IllFormed(
                    quick_xml::errors::IllFormedError::UnclosedReference,
                ) => 23,
                quick_xml::Error::Encoding(_) => 9,
                _ => 73,
            }),
        };
        if let Err(error) = result {
            self.error = error;
            self.finished = true;
        } else if detect_encoding && matches!(self.options.source, Some(Codec::Latin1)) {
            // The declaration borrowed this buffer. Transcode only its unread tail
            // once the token and its raw markup have both been consumed.
            let decoded = latin1(&input[self.consumed..]);
            input.truncate(self.consumed);
            input.extend(decoded);
        }
        Some(result)
    }

    pub fn compact(&mut self, input: &mut Vec<u8>) {
        input.drain(..self.consumed);
        self.consumed = 0;
        self.position = self.cursor;
    }

    fn handle(
        &mut self,
        event: Event<'_>,
        raw: &[u8],
        start: Position,
        events: &mut Events,
    ) -> Result<(), i64> {
        match event {
            Event::Start(tag) => self.open(
                &tag,
                start.walked(&raw[..raw.len().saturating_sub(1)]),
                events,
            )?,
            Event::Empty(tag) => {
                self.open(
                    &tag,
                    start.walked(&raw[..raw.len().saturating_sub(2)]),
                    events,
                )?;
                self.close(tag.name().as_ref(), events)?;
            }
            Event::End(tag) => self.close(tag.name().as_ref(), events)?,
            Event::Text(text) => {
                let text = text.into_inner();
                if self.elements.is_empty() {
                    if !text.trim().is_empty() {
                        return Err(if self.root { 5 } else { 4 });
                    }
                } else if !text.is_empty() {
                    let position = Position {
                        offset: start.offset,
                        ..self.cursor
                    };
                    self.characters(&text, position, events);
                }
            }
            Event::CData(text) => {
                if self.elements.is_empty() {
                    return Err(4);
                }
                let text = text.into_inner();
                let position = start.walked(&raw[..raw.len().saturating_sub(3)]);
                self.characters(&text, position, events);
            }
            Event::GeneralRef(reference) => {
                let name = reference.into_inner();
                if let Some(entry) = self.external.get(name.as_ref()) {
                    if !events.wants(Handler::External) {
                        return Ok(());
                    }
                    let data = [
                        self.encode(&name),
                        Value::Bool(false),
                        self.optional(entry.system_id.as_deref()),
                        self.optional(entry.public_id.as_deref()),
                    ];
                    events.emit(Handler::External, data, self.cursor);
                } else {
                    let text = self.entities.text(&name).map_err(|error| error.code)?;
                    self.characters(&text, self.cursor, events);
                }
            }
            Event::PI(_) if !events.wants(Handler::Pi) => {}
            Event::PI(pi) => {
                let target = pi.target();
                let data = pi.content();
                events.emit(
                    Handler::Pi,
                    [self.encode(target), self.encode(data.trim_start())],
                    self.cursor,
                );
            }
            Event::Comment(_) => {
                let comment = std::str::from_utf8(raw).map_err(|_| 9i64)?;
                if events.wants(Handler::Default) {
                    events.emit(Handler::Default, [self.encode(comment)], self.cursor);
                }
            }
            Event::Decl(declaration) => {
                if self.root || start.offset != usize::from(self.bom) * 3 {
                    return Err(64);
                }
                if self.options.source.is_none()
                    && let Some(Ok(encoding)) = declaration.encoding()
                {
                    self.options.source = Some(Codec::from_label(&encoding).ok_or(32i64)?);
                }
            }
            Event::DocType(doctype) => {
                if self.root {
                    return Err(5);
                }
                let text = doctype.into_inner();
                self.doctype(&text, events)?;
            }
            Event::Eof => {}
        }
        if events.wants(Handler::Default) {
            self.add_fallbacks(raw, &mut events.pending);
        }
        Ok(())
    }

    fn characters(&self, text: &str, pos: Position, events: &mut Events) {
        if events.wants(Handler::Text) && !text.is_empty() {
            events.emit(Handler::Text, [self.encode(text)], pos);
        }
    }

    fn encode(&self, text: &str) -> Value {
        match self.options.target {
            Codec::Utf8 => Value::from(text),
            codec => Value::from(codec.encode(text)),
        }
    }

    fn optional(&self, text: Option<&str>) -> Value {
        text.map_or(Value::Bool(false), |text| self.encode(text))
    }
}

fn latin1(data: &[u8]) -> Vec<u8> {
    data.iter()
        .copied()
        .map(char::from)
        .collect::<String>()
        .into_bytes()
}
