//! Making sense of a saved-state blob: what it looks like, whether it unwraps to text
//! (JUCE's binary XML, plain XML/JSON, zlib or gzip around either), and how two differ.

use crate::strings::hex_and_ascii;
use flate2::read::{GzDecoder, ZlibDecoder};
use similar::{ChangeTag, TextDiff};
use std::io::Read;

/// JUCE's `copyXmlToBinary` marker, followed by a little-endian length and the XML.
const JUCE_XML: &[u8] = b"VC2!";
const MAX_DIFF_LINES: usize = 80;
const MAX_BYTE_RANGES: usize = 24;

pub struct Decoded {
    /// How it was unwrapped, e.g. "JUCE XML" or "zlib → JSON".
    pub kind: String,
    pub extension: &'static str,
    pub text: String,
}

fn looks_textual(bytes: &[u8]) -> bool {
    let printable = bytes.iter().filter(|&&b| b == b'\n' || b == b'\r' || b == b'\t' || (0x20..0x7F).contains(&b) || b >= 0x80).count();
    !bytes.is_empty() && printable * 100 >= bytes.len() * 95
}

fn inflate(bytes: &[u8], gzip: bool) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let read = if gzip { GzDecoder::new(bytes).read_to_end(&mut out) } else { ZlibDecoder::new(bytes).read_to_end(&mut out) };
    read.ok().filter(|_| !out.is_empty()).map(|_| out)
}

fn is_zlib(bytes: &[u8]) -> bool {
    matches!(bytes, [0x78, second, ..] if [0x01, 0x5E, 0x9C, 0xDA].contains(second))
}

/// Unwraps `bytes` to text if it is one of the formats we recognise.
pub fn decode(bytes: &[u8]) -> Option<Decoded> {
    if let Some(rest) = bytes.strip_prefix(JUCE_XML) {
        let length = rest.get(..4).map(|n| u32::from_le_bytes(n.try_into().unwrap()) as usize)?;
        let xml = rest.get(4..4 + length).unwrap_or(&rest[4..]);
        let xml = xml.strip_suffix(&[0]).unwrap_or(xml);
        return Some(Decoded { kind: "JUCE XML".into(), extension: "xml", text: String::from_utf8_lossy(xml).into_owned() });
    }
    let gzip = bytes.starts_with(&[0x1F, 0x8B]);
    if gzip || is_zlib(bytes) {
        let inner = decode(&inflate(bytes, gzip)?)?;
        let wrapper = if gzip { "gzip" } else { "zlib" };
        return Some(Decoded { kind: format!("{wrapper} → {}", inner.kind), ..inner });
    }
    let first = bytes.iter().find(|b| !b.is_ascii_whitespace())?;
    let (kind, extension) = match first {
        b'<' => ("XML", "xml"),
        b'{' | b'[' => ("JSON", "json"),
        _ => ("text", "txt"),
    };
    looks_textual(bytes).then(|| Decoded { kind: kind.into(), extension, text: String::from_utf8_lossy(bytes).into_owned() })
}

/// Bits of information per byte: near 8 means compressed or encrypted.
fn entropy(bytes: &[u8]) -> f64 {
    let mut counts = [0usize; 256];
    bytes.iter().for_each(|&b| counts[b as usize] += 1);
    let n = bytes.len() as f64;
    counts.iter().filter(|&&c| c > 0).map(|&c| -(c as f64 / n) * (c as f64 / n).log2()).sum()
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// A description of a state blob for the report, decoded or not.
pub fn describe(bytes: &[u8]) -> Vec<String> {
    let mut lines = vec![format!("{} bytes, {:.2} bits/byte", bytes.len(), entropy(bytes))];
    if bytes.is_empty() {
        return lines;
    }
    lines.push(format!("starts: {}", hex_and_ascii(bytes, 32)));
    match decode(bytes) {
        Some(decoded) => lines.push(format!("decodes as {} ({} characters)", decoded.kind, decoded.text.len())),
        None => {
            let markers: [(&str, &[u8]); 5] = [("JUCE XML", JUCE_XML), ("<?xml", b"<?xml"), ("gzip", &[0x1F, 0x8B, 0x08]), ("zlib", &[0x78, 0x9C]), ("zlib", &[0x78, 0xDA])];
            for (name, marker) in markers {
                if let Some(at) = find(bytes, marker) {
                    lines.push(format!("{name} marker at offset {at} (a header before it?)"));
                }
            }
            if entropy(bytes) > 7.5 {
                lines.push("not recognised; looks compressed or encrypted".into());
            } else {
                lines.push("not recognised; looks like a structured binary format".into());
            }
        }
    }
    lines
}

/// Text arranged one element or attribute per line, so a line diff points at the change.
fn diffable(text: &str) -> String {
    text.replace("><", ">\n<").replace("\" ", "\"\n  ").replace(",\"", ",\n\"")
}

/// The changed lines between two decoded states.
pub fn diff_text(old: &str, new: &str) -> Vec<String> {
    diff_lines(&diffable(old), &diffable(new))
}

/// The changed lines between two texts, as "- old" / "+ new", capped.
pub fn diff_lines(old: &str, new: &str) -> Vec<String> {
    let diff = TextDiff::from_lines(old, new);
    let mut lines: Vec<String> = diff
        .iter_all_changes()
        .filter(|c| c.tag() != ChangeTag::Equal)
        .map(|c| format!("{}{}", if c.tag() == ChangeTag::Delete { "- " } else { "+ " }, c.value().trim_end()))
        .collect();
    cap(&mut lines, MAX_DIFF_LINES);
    lines
}

/// The changed byte ranges between two undecoded states (gaps under 8 bytes merged).
pub fn diff_bytes(old: &[u8], new: &[u8]) -> Vec<String> {
    let mut lines = Vec::new();
    if old.len() != new.len() {
        lines.push(format!("size {} → {} bytes", old.len(), new.len()));
    }
    let common = old.len().min(new.len());
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for at in (0..common).filter(|&i| old[i] != new[i]) {
        match ranges.last_mut() {
            Some((_, end)) if at <= *end + 8 => *end = at,
            _ => ranges.push((at, at)),
        }
    }
    lines.push(format!("{} changed range(s) in the first {common} bytes", ranges.len()));
    for &(start, end) in ranges.iter().take(MAX_BYTE_RANGES) {
        lines.push(format!("  @{start:>7} ({} bytes)", end - start + 1));
        lines.push(format!("      was {}", hex_and_ascii(&old[start..=end], 24)));
        lines.push(format!("      now {}", hex_and_ascii(&new[start..=end], 24)));
    }
    if ranges.len() > MAX_BYTE_RANGES {
        lines.push(format!("  … and {} more", ranges.len() - MAX_BYTE_RANGES));
    }
    lines
}

/// Whichever diff suits the pair: text when both decode the same way, bytes otherwise.
pub fn diff(old: &[u8], new: &[u8]) -> Vec<String> {
    if old == new {
        return vec!["unchanged".into()];
    }
    match (decode(old), decode(new)) {
        (Some(a), Some(b)) if a.kind == b.kind => diff_text(&a.text, &b.text),
        _ => diff_bytes(old, new),
    }
}

fn cap(lines: &mut Vec<String>, limit: usize) {
    if lines.len() > limit {
        let more = lines.len() - limit;
        lines.truncate(limit);
        lines.push(format!("… and {more} more changed lines"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::ZlibEncoder;
    use std::io::Write;

    fn juce(xml: &str) -> Vec<u8> {
        let mut bytes = JUCE_XML.to_vec();
        bytes.extend((xml.len() as u32 + 1).to_le_bytes());
        bytes.extend(xml.as_bytes());
        bytes.push(0);
        bytes
    }

    #[test]
    fn unwraps_juce_xml_inside_zlib() {
        let mut encoder = ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&juce("<P a=\"1\"/>")).unwrap();
        let decoded = decode(&encoder.finish().unwrap()).unwrap();
        assert_eq!(decoded.kind, "zlib → JUCE XML");
        assert_eq!(decoded.text, "<P a=\"1\"/>");
    }

    #[test]
    fn text_diff_points_at_the_attribute() {
        let lines = diff(&juce("<P a=\"1\" b=\"2\"/>"), &juce("<P a=\"1\" b=\"3\"/>"));
        assert_eq!(lines, vec!["-   b=\"2\"/>", "+   b=\"3\"/>"]);
    }

    #[test]
    fn byte_diff_merges_near_changes() {
        let old = vec![0u8; 64];
        let mut new = old.clone();
        new[10] = 1;
        new[14] = 1;
        new[40] = 1;
        let lines = diff_bytes(&old, &new);
        assert_eq!(lines[0], "2 changed range(s) in the first 64 bytes");
    }

    #[test]
    fn binary_is_not_text() {
        assert!(decode(&[0, 1, 2, 3, 200, 7, 9]).is_none());
    }
}
