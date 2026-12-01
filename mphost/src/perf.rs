//! The sound inside multi/poly native's saved state. Its JUCE XML carries the Performance in a
//! `performanceObject` attribute: a JUCE base64 MemoryBlock ("<size>.<chars>") holding an
//! uncompressed protobuf. This finds the mod routings in it (a source ID and an intensity
//! nested under each destination) and rewrites one routing's intensity in place.

use crate::Result;
use std::ops::Range;

const ATTRIBUTE: &[u8] = b"performanceObject=\"";
const JUCE_XML: &[u8] = b"VC2!";
const ALPHABET: &[u8; 64] = b".ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+";

// ---- JUCE base64 (MemoryBlock::toBase64Encoding: least-significant bits first) -------------

pub fn juce_decode(text: &[u8]) -> Result<Vec<u8>> {
    let dot = text.iter().position(|&c| c == b'.').ok_or("no size prefix in the performance data")?;
    let size: usize = std::str::from_utf8(&text[..dot])?.parse()?;
    let (mut bits, mut count, mut out) = (0u32, 0, Vec::with_capacity(size));
    for &c in &text[dot + 1..] {
        let digit = ALPHABET.iter().position(|&a| a == c).ok_or("bad character in the performance data")?;
        bits |= (digit as u32) << count;
        count += 6;
        while count >= 8 {
            out.push(bits as u8);
            bits >>= 8;
            count -= 8;
        }
    }
    out.truncate(size);
    if out.len() < size {
        return Err("the performance data is shorter than its size prefix".into());
    }
    Ok(out)
}

pub fn juce_encode(data: &[u8]) -> Vec<u8> {
    let mut out = format!("{}.", data.len()).into_bytes();
    let (mut bits, mut count) = (0u32, 0);
    for &byte in data {
        bits |= (byte as u32) << count;
        count += 8;
        while count >= 6 {
            out.push(ALPHABET[(bits & 63) as usize]);
            bits >>= 6;
            count -= 6;
        }
    }
    if count > 0 {
        out.push(ALPHABET[(bits & 63) as usize]);
    }
    out
}

// ---- Protobuf wire format (no schema) ------------------------------------------------------

#[derive(Clone)]
enum Wire {
    Varint(u64),
    Fixed64,
    Fixed32,
    Len,
}

#[derive(Clone)]
struct Field {
    number: u64,
    wire: Wire,
    /// Where the field's key starts, so it can be copied or replaced whole.
    start: usize,
    /// The value's bytes (for Len, the payload), as a range of the whole blob.
    value: Range<usize>,
}

fn varint(data: &[u8], at: &mut usize, end: usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *data.get(*at).filter(|_| *at < end)?;
        *at += 1;
        value |= ((byte & 0x7F) as u64) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

/// Parses `range` of `data` as one whole message, or None if it isn't one.
fn fields(data: &[u8], range: Range<usize>) -> Option<Vec<Field>> {
    let (mut at, end, mut out) = (range.start, range.end, Vec::new());
    while at < end {
        let start = at;
        let key = varint(data, &mut at, end)?;
        let number = key >> 3;
        if number == 0 {
            return None;
        }
        let (wire, length) = match key & 7 {
            0 => (Wire::Varint(varint(data, &mut at, end)?), 0),
            1 => (Wire::Fixed64, 8),
            2 => (Wire::Len, varint(data, &mut at, end)? as usize),
            5 => (Wire::Fixed32, 4),
            _ => return None,
        };
        let value = at..at.checked_add(length).filter(|&e| e <= end)?;
        at = value.end;
        out.push(Field { number, wire, start, value });
    }
    Some(out)
}

fn varint_bytes(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
    out
}

/// A length-delimited field, encoded.
fn len_field(number: u64, payload: &[u8]) -> Vec<u8> {
    [varint_bytes((number << 3) | 2), varint_bytes(payload.len() as u64), payload.to_vec()].concat()
}

/// The message in `range` with the Len field at `path` (field numbers and occurrences, from
/// that message down) given a new payload; every enclosing length is re-encoded.
fn replace_at(data: &[u8], range: Range<usize>, path: &[(u64, usize)], payload: &[u8]) -> Option<Vec<u8>> {
    let (&(number, occurrence), rest) = path.split_first()?;
    let list = fields(data, range)?;
    let mut out = Vec::new();
    let mut found = false;
    for (index, field) in numbered(&list) {
        if field.number == number && index == occurrence && matches!(field.wire, Wire::Len) {
            let inner = if rest.is_empty() { payload.to_vec() } else { replace_at(data, field.value.clone(), rest, payload)? };
            out.extend(len_field(number, &inner));
            found = true;
        } else {
            out.extend_from_slice(&data[field.start..field.value.end]);
        }
    }
    found.then_some(out)
}

/// The payload of the Len field at `path` in a whole message.
fn payload_at(data: &[u8], path: &[(u64, usize)]) -> Option<Range<usize>> {
    let mut range = 0..data.len();
    for &(number, occurrence) in path {
        let list = fields(data, range)?;
        let (_, field) = numbered(&list).into_iter().find(|(i, f)| f.number == number && *i == occurrence && matches!(f.wire, Wire::Len))?;
        range = field.value.clone();
    }
    Some(range)
}

/// The text of each top-level Len field numbered `number` that reads as text.
pub fn texts(data: &[u8], number: u64) -> Vec<String> {
    fields(data, 0..data.len())
        .unwrap_or_default()
        .iter()
        .filter(|f| f.number == number && matches!(f.wire, Wire::Len) && is_text(&data[f.value.clone()]))
        .map(|f| String::from_utf8_lossy(&data[f.value.clone()]).into_owned())
        .collect()
}

/// The payloads of each top-level Len field numbered `number`.
pub fn payloads(data: &[u8], number: u64) -> Vec<&[u8]> {
    fields(data, 0..data.len())
        .unwrap_or_default()
        .iter()
        .filter(|f| f.number == number && matches!(f.wire, Wire::Len))
        .map(|f| &data[f.value.clone()])
        .collect()
}

fn is_text(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok_and(|s| !s.is_empty() && s.chars().all(|c| !c.is_control()))
}

/// The submessage in a Len field, unless it reads better as text.
fn submessage(data: &[u8], field: &Field) -> Option<Vec<Field>> {
    match field.wire {
        Wire::Len if !is_text(&data[field.value.clone()]) => fields(data, field.value.clone()),
        _ => None,
    }
}

fn fixed32(data: &[u8], field: &Field) -> Option<f32> {
    matches!(field.wire, Wire::Fixed32).then(|| f32::from_le_bytes(data[field.value.clone()].try_into().unwrap()))
}

/// Field numbers with an occurrence index where a number repeats: "2.10.2[1].30".
fn path_text(path: &[(u64, usize)]) -> String {
    let parts: Vec<String> = path.iter().map(|&(n, i)| if i == 0 { n.to_string() } else { format!("{n}[{i}]") }).collect();
    parts.join(".")
}

/// Each field with its occurrence index among fields of the same number.
fn numbered(list: &[Field]) -> Vec<(usize, &Field)> {
    let mut seen = std::collections::HashMap::new();
    list.iter()
        .map(|f| {
            let n = seen.entry(f.number).or_insert(0usize);
            *n += 1;
            (*n - 1, f)
        })
        .collect()
}

// ---- Routings ------------------------------------------------------------------------------

#[derive(Clone)]
pub struct Routing {
    /// Which layer it belongs to (the top-level layer message it sits in).
    pub layer: Option<char>,
    /// Where its destination parameter sits in the protobuf, and its index among that
    /// destination's routings.
    pub destination: String,
    pub index: usize,
    pub source: u64,
    pub intensity: f32,
    /// The destination's own value, stored beside its routings (helps name it).
    pub base: Option<f32>,
    intensity_at: usize,
}

/// Where routing records sit: destination / 2 (value and routings) / 2 (list) / 1[k] (record).
const ROUTING_TAIL: [u64; 3] = [2, 2, 1];

/// A routing record, {1: {1: source}, 2: {4: intensity}, 3: {1: flag}?}, at a routing place.
fn as_routing(data: &[u8], path: &[(u64, usize)], list: &[Field]) -> Option<(u64, f32, usize)> {
    let tail: Vec<u64> = path.iter().rev().take(3).rev().map(|&(n, _)| n).collect();
    if tail != ROUTING_TAIL || !list.iter().all(|f| (1..=3).contains(&f.number)) {
        return None;
    }
    let source = list.iter().find(|f| f.number == 1).and_then(|f| submessage(data, f))?;
    let [Field { number: 1, wire: Wire::Varint(source), .. }] = source.as_slice() else { return None };
    let amount = list.iter().find(|f| f.number == 2).and_then(|f| submessage(data, f))?;
    let [intensity @ Field { number: 4, wire: Wire::Fixed32, .. }] = amount.as_slice() else { return None };
    Some((*source, fixed32(data, intensity)?, intensity.value.start))
}

struct Walker<'a> {
    data: &'a [u8],
    path: Vec<(u64, usize)>,
    parents: Vec<Vec<Field>>,
    found: Vec<Routing>,
}

impl Walker<'_> {
    fn walk(&mut self, list: Vec<Field>) {
        if let Some((source, intensity, intensity_at)) = as_routing(self.data, &self.path, &list) {
            self.found.push(self.routing(source, intensity, intensity_at));
            return;
        }
        self.parents.push(list.clone());
        for (occurrence, field) in numbered(&list) {
            if let Some(child) = submessage(self.data, field) {
                self.path.push((field.number, occurrence));
                self.walk(child);
                self.path.pop();
            }
        }
        self.parents.pop();
    }

    /// The routing at the current path: …/destination/2/2/1[index].
    fn routing(&self, source: u64, intensity: f32, intensity_at: usize) -> Routing {
        let depth = self.path.len();
        let layer = match self.path.first() {
            Some(&(2, k)) if k < 4 => Some((b'A' + k as u8) as char),
            _ => None,
        };
        // The destination's value sits beside its routing list, as field 1 of the grandparent.
        let base = depth
            .checked_sub(2)
            .and_then(|i| self.parents.get(i))
            .and_then(|g| g.iter().find(|f| f.number == 1))
            .and_then(|f| fixed32(self.data, f));
        Routing {
            layer,
            destination: path_text(&self.path[..depth.saturating_sub(3)]),
            index: self.path.last().map_or(0, |&(_, i)| i),
            source,
            intensity,
            base,
            intensity_at,
        }
    }
}

// ---- The Performance -----------------------------------------------------------------------

pub struct Performance {
    state: Vec<u8>,
    /// Where the attribute's value sits in the state.
    value: Range<usize>,
    pub data: Vec<u8>,
}

impl Performance {
    pub fn read(state: &[u8]) -> Result<Self> {
        let start = state.windows(ATTRIBUTE.len()).position(|w| w == ATTRIBUTE).ok_or("no performanceObject in this state")? + ATTRIBUTE.len();
        let length = state[start..].iter().position(|&c| c == b'"').ok_or("unterminated performanceObject")?;
        let value = start..start + length;
        Ok(Self { data: juce_decode(&state[value.clone()])?, state: state.to_vec(), value })
    }

    pub fn routings(&self) -> Vec<Routing> {
        let mut walker = Walker { data: &self.data, path: Vec::new(), parents: Vec::new(), found: Vec::new() };
        if let Some(top) = fields(&self.data, 0..self.data.len()) {
            walker.walk(top);
        }
        walker.found
    }

    /// The whole plugin state again, with `routing`'s intensity set to `intensity`.
    pub fn state_with_intensity(&self, routing: &Routing, intensity: f32) -> Vec<u8> {
        let mut data = self.data.clone();
        data[routing.intensity_at..routing.intensity_at + 4].copy_from_slice(&intensity.to_le_bytes());
        self.state_with_data(&data)
    }

    fn state_with_data(&self, data: &[u8]) -> Vec<u8> {
        let encoded = juce_encode(data);
        let mut state = [&self.state[..self.value.start], &encoded[..], &self.state[self.value.end..]].concat();
        // Keep JUCE's XML length header right if the attribute changed length.
        if state.starts_with(JUCE_XML) {
            let old = u32::from_le_bytes(state[4..8].try_into().unwrap()) as i64;
            let new = old + encoded.len() as i64 - self.value.len() as i64;
            state[4..8].copy_from_slice(&(new as u32).to_le_bytes());
        }
        state
    }

    /// Where a layer's Program sits: layer (top-level field 2, by index) / slot 10 / program 2.
    fn program_path(layer: usize) -> [(u64, usize); 3] {
        [(2, layer), (10, 0), (2, 0)]
    }

    /// The Program loaded in `layer` (0 = A), as protobuf.
    pub fn layer_program(&self, layer: usize) -> Option<&[u8]> {
        payload_at(&self.data, &Self::program_path(layer)).map(|r| &self.data[r])
    }

    /// The name of the Program in `layer`, as Korg stores it (a leading space sorts it first).
    pub fn layer_program_name(&self, layer: usize) -> Option<String> {
        self.layer_program(layer).and_then(|p| texts(p, 1).into_iter().next())
    }

    /// The whole plugin state again, with `program` (a library Program, its own id appended
    /// as field 8, as a loaded one carries it) in `layer`.
    pub fn state_with_layer_program(&self, layer: usize, program: &[u8], uuid: &[u8; 16]) -> Result<Vec<u8>> {
        let program = [program.to_vec(), len_field(8, uuid)].concat();
        let data = replace_at(&self.data, 0..self.data.len(), &Self::program_path(layer), &program).ok_or("this performance has no such layer slot")?;
        Ok(self.state_with_data(&data))
    }

    /// Where oscillator `osc` (0–3) of a layer's Program keeps its wavetable's id (16 bytes;
    /// all zeros means Korg's default table).
    fn wavetable_path(layer: usize, osc: usize) -> Vec<(u64, usize)> {
        let mut path = Self::program_path(layer).to_vec();
        path.extend([(3, 0), (3, 0), (12, 0), (1, osc), (4, 0), (1, 0), (1, 0)]);
        path
    }

    /// The id of the wavetable oscillator `osc` (0–3) of `layer` plays.
    pub fn layer_wavetable(&self, layer: usize, osc: usize) -> Option<[u8; 16]> {
        payload_at(&self.data, &Self::wavetable_path(layer, osc)).and_then(|r| self.data[r].try_into().ok())
    }

    /// The whole plugin state again, with oscillator `osc` of `layer` on the wavetable `uuid`.
    pub fn state_with_layer_wavetable(&self, layer: usize, osc: usize, uuid: &[u8; 16]) -> Result<Vec<u8>> {
        let data = replace_at(&self.data, 0..self.data.len(), &Self::wavetable_path(layer, osc), uuid).ok_or("this layer's oscillator has no wavetable setting")?;
        Ok(self.state_with_data(&data))
    }

    /// The state with the performance blob left out, for diffing the rest of it.
    pub fn state_without_data(&self) -> Vec<u8> {
        [&self.state[..self.value.start], "…".as_bytes(), &self.state[self.value.end..]].concat()
    }

    /// One line per leaf field ("path value"), for line diffs between snapshots.
    pub fn flatten(&self) -> String {
        fn leaves(data: &[u8], list: &[Field], prefix: &str, out: &mut String) {
            for (occurrence, field) in numbered(list) {
                let path = if occurrence == 0 { format!("{prefix}{}", field.number) } else { format!("{prefix}{}[{occurrence}]", field.number) };
                let bytes = &data[field.value.clone()];
                let value = match &field.wire {
                    Wire::Varint(v) => v.to_string(),
                    Wire::Fixed32 => format!("{}f", fixed32(data, field).unwrap()),
                    Wire::Fixed64 => format!("{}d", f64::from_le_bytes(bytes.try_into().unwrap())),
                    Wire::Len => match submessage(data, field) {
                        Some(child) => {
                            leaves(data, &child, &format!("{path}."), out);
                            continue;
                        }
                        None if is_text(bytes) => format!("{:?}", String::from_utf8_lossy(bytes)),
                        None => format!("<{} bytes>", bytes.len()),
                    },
                };
                out.push_str(&format!("{path} {value}\n"));
            }
        }
        let mut out = String::new();
        if let Some(top) = fields(&self.data, 0..self.data.len()) {
            leaves(&self.data, &top, "", &mut out);
        }
        out
    }
}

/// Routings added, removed or re-weighted between two reads, one line each.
pub fn routing_changes(old: &[Routing], new: &[Routing]) -> Vec<String> {
    let added = new.iter().filter(|r| r.find_in(old).is_none()).map(|r| format!("+ {}", r.describe()));
    let removed = old.iter().filter(|r| r.find_in(new).is_none()).map(|r| format!("- {}", r.describe()));
    let changed = new.iter().filter_map(|r| {
        let was = r.find_in(old)?;
        (was.intensity != r.intensity).then(|| format!("~ {}  (was {})", r.describe(), was.intensity))
    });
    added.chain(removed).chain(changed).collect()
}

/// Mod sources identified by adding one routing from each in Korg's panel (Nov 2026 snap run).
const SOURCES: [(u64, &str); 12] = [
    (1, "Mod wheel"),
    (259, "Aftertouch"),
    (266, "Note number"),
    (267, "Velocity"),
    (403, "Mod Knob 1"),
    (20003, "Filter A EG"),
    (20004, "Filter B EG"),
    (20006, "Filter A LFO"),
    (20007, "Filter B LFO"),
    (20009, "Pitch LFO"),
    (20010, "PW/M LFO"),
    (40000, "Amp EG"),
];

pub fn source_name(id: u64) -> Option<&'static str> {
    SOURCES.iter().find(|(s, _)| *s == id).map(|(_, n)| *n)
}

impl Routing {
    pub fn describe(&self) -> String {
        let layer = self.layer.map_or("-".to_string(), |l| l.to_string());
        let base = self.base.map_or(String::new(), |b| format!("  (destination value {b})"));
        let source = source_name(self.source).map_or(self.source.to_string(), |n| format!("{n} ({})", self.source));
        format!("layer {layer}  dest {} #{}  from {source:<20}  intensity {:>9.3}{base}", self.destination, self.index, self.intensity)
    }

    /// The same routing in another read of the state (same place, same source).
    pub fn find_in<'a>(&self, routings: &'a [Routing]) -> Option<&'a Routing> {
        routings.iter().find(|r| r.destination == self.destination && r.index == self.index && r.source == self.source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint_bytes(mut v: u64) -> Vec<u8> {
        let mut out = Vec::new();
        while v >= 0x80 {
            out.push((v as u8) | 0x80);
            v >>= 7;
        }
        out.push(v as u8);
        out
    }

    fn message(fields: &[(u64, &[u8])]) -> Vec<u8> {
        fields.iter().flat_map(|(n, payload)| [varint_bytes((n << 3) | 2), varint_bytes(payload.len() as u64), payload.to_vec()].concat()).collect()
    }

    /// A destination {1: value, 2: {1: routing}} inside layer field 2.
    fn performance_with_routing(intensity: f32) -> Vec<u8> {
        let source = [0x08, 0xA3, 0x9C, 0x01]; // field 1 varint 20003
        let amount = [&[0x25][..], &intensity.to_le_bytes()].concat(); // field 4 fixed32
        let routing = message(&[(1, &source), (2, &amount), (3, &[0x08, 0x01])]);
        let list = message(&[(1, &routing)]);
        let value = [&[0x0D][..], &138f32.to_le_bytes()].concat();
        let holder = [value, message(&[(2, &list)])].concat();
        let destination = message(&[(2, &holder)]);
        let layer = message(&[(1, b"Layer A"), (30, &destination)]);
        message(&[(1, b"Init"), (2, &layer)])
    }

    fn state_for(data: &[u8]) -> Vec<u8> {
        let xml = [&b"<PluginState performanceObject=\""[..], &juce_encode(data), b"\"/>"].concat();
        [JUCE_XML, &((xml.len() + 1) as u32).to_le_bytes(), &xml, &[0]].concat()
    }

    #[test]
    fn juce_base64_round_trips() {
        for data in [vec![], vec![1], vec![0xFF, 0x00, 0x7E], (0..=255).collect::<Vec<u8>>()] {
            assert_eq!(juce_decode(&juce_encode(&data)).unwrap(), data);
        }
    }

    #[test]
    fn finds_the_routing_and_rewrites_its_intensity() {
        let perf = Performance::read(&state_for(&performance_with_routing(0.0))).unwrap();
        let routings = perf.routings();
        assert_eq!(routings.len(), 1);
        let r = &routings[0];
        assert_eq!((r.layer, r.source, r.intensity, r.base), (Some('A'), 20003, 0.0, Some(138.0)));

        let poked = Performance::read(&perf.state_with_intensity(r, 41.5)).unwrap();
        assert_eq!(poked.data, performance_with_routing(41.5));
        assert_eq!(r.find_in(&poked.routings()).unwrap().intensity, 41.5);
    }
}
