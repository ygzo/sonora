use super::{Error, MAX_RESPONSE_BYTES};
use quick_xml::events::{BytesCData, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};

fn start_tag(tag: &BytesStart<'_>) -> Result<BytesStart<'static>, Error> {
    let name = String::from_utf8(tag.name().as_ref().to_vec()).map_err(|_| Error::InvalidXml)?;
    let mut out = BytesStart::new(name);
    for attr in tag.attributes() {
        let attr = attr.map_err(|_| Error::InvalidXml)?;
        let value = attr.unescape_value().map_err(|_| Error::InvalidXml)?;
        if attr.key.as_ref() == b"itunes:timing" && value == "Word" {
            out.push_attribute((attr.key.as_ref(), b"Line".as_slice()));
        } else {
            // The source attribute is already escaped; retain its bytes.
            out.push_attribute(attr);
        }
    }
    Ok(out)
}

fn collapse_spaces(input: &str, previous_space: &mut bool) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch != ' ' || !*previous_space {
            out.push(ch);
        }
        *previous_space = ch == ' ';
    }
    out
}

/// Convert word-timed TTML to line timing, preserving translations,
/// transliterations, line attributes and non-span elements (including `<br/>`).
/// Removes span wrappers, collapses ASCII spaces within p/text content, and
/// retains UTF-8 and XML entities. Namespace-bearing spans are retained to keep
/// their descendants valid; ordinary per-word spans are removed.
pub fn line_timed_ttml(input: &str) -> Result<String, Error> {
    if input.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    let mut reader = Reader::from_str(input);
    reader.trim_text(false);
    let mut writer = Writer::new(Vec::new());
    let mut stack: Vec<(Vec<u8>, bool, bool)> = Vec::new();
    let mut roots = 0;
    let mut text_depth = 0usize;
    let mut previous_space = false;
    loop {
        let event = reader.read_event().map_err(|_| Error::InvalidXml)?;
        match event {
            Event::Start(ref tag) | Event::Empty(ref tag) => {
                let local = tag.local_name();
                let is_span = local.as_ref() == b"span";
                let is_text = matches!(local.as_ref(), b"p" | b"text");
                if stack.is_empty() {
                    roots += 1;
                }
                if roots > 1 {
                    return Err(Error::InvalidXml);
                }
                let removed = is_span
                    && !tag.attributes().any(|a| {
                        a.map(|a| {
                            a.key.as_ref() == b"xmlns" || a.key.as_ref().starts_with(b"xmlns:")
                        })
                        .unwrap_or(true)
                    });
                if !removed {
                    let tag = start_tag(tag)?;
                    writer
                        .write_event(if matches!(event, Event::Empty(_)) {
                            Event::Empty(tag)
                        } else {
                            Event::Start(tag)
                        })
                        .map_err(|_| Error::InvalidXml)?;
                    if local.as_ref() == b"br" {
                        previous_space = false;
                    }
                }
                if matches!(event, Event::Start(_)) {
                    if is_text {
                        text_depth += 1;
                        previous_space = false;
                    }
                    stack.push((tag.name().as_ref().to_vec(), is_text, removed));
                }
            }
            Event::End(ref tag) => {
                let (name, is_text, removed) = stack.pop().ok_or(Error::InvalidXml)?;
                if name != tag.name().as_ref() {
                    return Err(Error::InvalidXml);
                }
                if is_text {
                    text_depth -= 1;
                    previous_space = false;
                }
                if !removed {
                    writer.write_event(event).map_err(|_| Error::InvalidXml)?;
                }
            }
            Event::Text(ref text) if text_depth > 0 => {
                let decoded = text.unescape().map_err(|_| Error::InvalidXml)?;
                let collapsed = collapse_spaces(&decoded, &mut previous_space);
                writer
                    .write_event(Event::Text(BytesText::new(&collapsed)))
                    .map_err(|_| Error::InvalidXml)?;
            }
            Event::CData(ref text) if text_depth > 0 => {
                let decoded = std::str::from_utf8(text).map_err(|_| Error::InvalidXml)?;
                let collapsed = collapse_spaces(decoded, &mut previous_space);
                writer
                    .write_event(Event::CData(BytesCData::new(&collapsed)))
                    .map_err(|_| Error::InvalidXml)?;
            }
            Event::CData(_) if stack.is_empty() => return Err(Error::InvalidXml),
            Event::DocType(_) => return Err(Error::InvalidXml),
            Event::Text(ref text) if stack.is_empty() => {
                if !text
                    .unescape()
                    .map_err(|_| Error::InvalidXml)?
                    .trim()
                    .is_empty()
                {
                    return Err(Error::InvalidXml);
                }
                writer.write_event(event).map_err(|_| Error::InvalidXml)?;
            }
            Event::Eof => {
                if !stack.is_empty() || roots != 1 {
                    return Err(Error::InvalidXml);
                }
                break;
            }
            _ => writer.write_event(event).map_err(|_| Error::InvalidXml)?,
        }
    }
    String::from_utf8(writer.into_inner()).map_err(|_| Error::InvalidXml)
}
