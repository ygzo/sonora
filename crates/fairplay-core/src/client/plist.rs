//! Bounded UTF-8 XML plist dictionary decoding for wrapper HTTP boundaries.
use super::{Error, MAX_RESPONSE_BYTES};
use base64::{engine::general_purpose::STANDARD, Engine};
use quick_xml::{events::Event, Reader};
use std::collections::BTreeMap;

const BAD_PLIST: Error = Error::InvalidInput("XML plist");

pub(super) fn xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

pub(super) fn dictionary(input: &[u8]) -> Result<BTreeMap<String, Value>, Error> {
    if input.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    let text = std::str::from_utf8(input).map_err(|_| BAD_PLIST)?;
    if !text.chars().all(xml_char) {
        return Err(BAD_PLIST);
    }
    let mut parser = Plist {
        reader: Reader::from_str(text),
        input,
        nodes: 0,
    };
    let root = parser.next()?;
    match root {
        Event::Start(ref tag) if tag.name().as_ref() == b"plist" => {
            // Only the standard version attribute is meaningful; no namespaces.
            for attr in tag.attributes() {
                let attr = attr.map_err(|_| BAD_PLIST)?;
                if attr.key.as_ref() != b"version"
                    || attr.unescape_value().map_err(|_| BAD_PLIST)? != "1.0"
                {
                    return Err(BAD_PLIST);
                }
            }
        }
        _ => return Err(BAD_PLIST),
    }
    let dict = parser.next()?;
    let fields = match dict {
        Event::Start(ref tag)
            if tag.name().as_ref() == b"dict" && tag.attributes().next().is_none() =>
        {
            parser.dict(1)?
        }
        Event::Empty(ref tag)
            if tag.name().as_ref() == b"dict" && tag.attributes().next().is_none() =>
        {
            BTreeMap::new()
        }
        _ => return Err(BAD_PLIST),
    };
    if !matches!(parser.next()?, Event::End(tag) if tag.name().as_ref() == b"plist")
        || !matches!(parser.next()?, Event::Eof)
    {
        return Err(BAD_PLIST);
    }
    Ok(fields)
}

pub(super) enum Value {
    String(String),
    Data(Vec<u8>),
    Integer(String),
    Dictionary(BTreeMap<String, Value>),
    Array(Vec<Value>),
    Boolean(bool),
    Other,
}
struct Plist<'a> {
    reader: Reader<&'a [u8]>,
    input: &'a [u8],
    nodes: usize,
}
impl<'a> Plist<'a> {
    fn read(&mut self) -> Result<Event<'a>, Error> {
        let event = self.reader.read_event().map_err(|_| BAD_PLIST)?;
        // quick-xml 0.31 accepts an EOF-terminated closing tag without `>`.
        // Check lexical closure as well as its matching element name.
        if !matches!(event, Event::Text(_) | Event::Eof)
            && self
                .input
                .get(self.reader.buffer_position().saturating_sub(1))
                != Some(&b'>')
        {
            return Err(BAD_PLIST);
        }
        Ok(event)
    }
    fn next(&mut self) -> Result<Event<'a>, Error> {
        loop {
            let event = self.read()?;
            match event {
                Event::Comment(_) => (),
                Event::Decl(_) | Event::DocType(_) if self.nodes == 0 => (),
                Event::Text(ref t) if t.as_ref().iter().all(u8::is_ascii_whitespace) => (),
                _ => {
                    self.nodes += 1;
                    if self.nodes > 100_000 {
                        return Err(BAD_PLIST);
                    }
                    return Ok(event);
                }
            }
        }
    }
    fn scalar(&mut self, name: &[u8]) -> Result<String, Error> {
        let mut text = String::new();
        loop {
            match self.read()? {
                Event::Text(t) => text.push_str(&t.unescape().map_err(|_| BAD_PLIST)?),
                Event::CData(t) => text.push_str(std::str::from_utf8(&t).map_err(|_| BAD_PLIST)?),
                Event::Comment(_) => (),
                Event::End(tag) if tag.name().as_ref() == name => {
                    if !text.chars().all(xml_char) {
                        return Err(BAD_PLIST);
                    }
                    return Ok(text);
                }
                _ => return Err(BAD_PLIST),
            }
        }
    }
    fn dict(&mut self, depth: usize) -> Result<BTreeMap<String, Value>, Error> {
        if depth > 64 {
            return Err(BAD_PLIST);
        }
        let mut fields = BTreeMap::new();
        loop {
            let key = match self.next()? {
                Event::End(tag) if tag.name().as_ref() == b"dict" => return Ok(fields),
                Event::Start(tag)
                    if tag.name().as_ref() == b"key" && tag.attributes().next().is_none() =>
                {
                    self.scalar(b"key")?
                }
                Event::Empty(tag)
                    if tag.name().as_ref() == b"key" && tag.attributes().next().is_none() =>
                {
                    String::new()
                }
                _ => return Err(BAD_PLIST),
            };
            if fields.contains_key(&key) {
                return Err(BAD_PLIST);
            }
            let event = self.next()?;
            let value = self.value(event, depth + 1)?;
            fields.insert(key, value);
        }
    }
    fn value(&mut self, event: Event<'a>, depth: usize) -> Result<Value, Error> {
        if depth > 64 {
            return Err(BAD_PLIST);
        }
        let (tag, empty) = match event {
            Event::Start(tag) => (tag, false),
            Event::Empty(tag) => (tag, true),
            _ => return Err(BAD_PLIST),
        };
        if tag.attributes().next().is_some() {
            return Err(BAD_PLIST);
        }
        let name = tag.name();
        let name = name.as_ref();
        match name {
            b"dict" => Ok(Value::Dictionary(if empty {
                BTreeMap::new()
            } else {
                self.dict(depth)?
            })),
            b"array" => {
                let mut values = Vec::new();
                if !empty {
                    loop {
                        let event = self.next()?;
                        if matches!(&event, Event::End(tag) if tag.name().as_ref() == b"array") {
                            break;
                        }
                        values.push(self.value(event, depth + 1)?);
                    }
                }
                Ok(Value::Array(values))
            }
            b"string" | b"data" | b"integer" | b"real" | b"date" | b"true" | b"false" => {
                let text = if empty {
                    String::new()
                } else {
                    self.scalar(name)?
                };
                match name {
                    b"string" => Ok(Value::String(text)),
                    b"integer" => Ok(Value::Integer(text)),
                    b"data" => {
                        let compact: Vec<u8> =
                            text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
                        Ok(Value::Data(
                            STANDARD
                                .decode(compact)
                                .map_err(|_| Error::InvalidBase64("plist data"))?,
                        ))
                    }
                    b"true" | b"false" if !text.trim().is_empty() => Err(BAD_PLIST),
                    b"true" | b"false" => Ok(Value::Boolean(name == b"true")),
                    _ => Ok(Value::Other),
                }
            }
            _ => Err(BAD_PLIST),
        }
    }
}
