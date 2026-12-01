//! multi/poly native's sound library: one file per object under its Database\Data folder,
//! each a "Korg" container: the magic, a little-endian header length, a protobuf header
//! naming the chunks (field 2: {1: name, …}), then each chunk as a little-endian length and
//! its bytes. A Program (a layer patch) is chunk "Program", the same protobuf a Performance
//! keeps in a layer's slot. Files are named by their object's UUID.

use crate::perf::{payloads, texts};
use crate::Result;
use std::path::{Path, PathBuf};

const MAGIC: &[u8] = b"Korg";

/// Where the library lives for all users on Windows.
pub fn default_folder() -> PathBuf {
    let public = std::env::var_os("PUBLIC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"));
    public.join(r"Documents\KORG\multipoly native\System\Internal\Database\Data")
}

fn u32_at(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// The chunks of a container, by name, in order.
pub fn chunks(bytes: &[u8]) -> Option<Vec<(String, &[u8])>> {
    if !bytes.starts_with(MAGIC) {
        return None;
    }
    let header_len = u32_at(bytes, 4)?;
    let header = bytes.get(8..8 + header_len)?;
    let names: Vec<String> = payloads(header, 2).iter().map(|c| texts(c, 1).into_iter().next().unwrap_or_default()).collect();
    let mut at = 8 + header_len;
    let mut out = Vec::new();
    for name in names {
        let length = u32_at(bytes, at)?;
        out.push((name, bytes.get(at + 4..at + 4 + length)?));
        at += 4 + length;
    }
    Some(out)
}

pub struct Entry {
    pub name: String,
    pub uuid: [u8; 16],
    pub path: PathBuf,
}

impl Entry {
    /// The object's first chunk (its own data).
    pub fn data(&self) -> Result<Vec<u8>> {
        let bytes = std::fs::read(&self.path)?;
        let (_, data) = chunks(&bytes).and_then(|c| c.into_iter().next()).ok_or("not a Korg container")?;
        Ok(data.to_vec())
    }
}

fn uuid_from_name(path: &Path) -> Option<[u8; 16]> {
    let hex: String = path.file_name()?.to_str()?.chars().filter(|c| *c != '-').collect();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok()).collect::<Option<_>>()?;
    bytes.try_into().ok()
}

/// Every object of `kind` ("Program", "Performance", "WaveTable"…) in the library, by name.
pub fn scan(folder: &Path, kind: &str) -> Result<Vec<Entry>> {
    let mut found = Vec::new();
    for bucket in std::fs::read_dir(folder).map_err(|e| format!("can't read {}: {e}", folder.display()))?.flatten() {
        for file in std::fs::read_dir(bucket.path()).into_iter().flatten().flatten() {
            let path = file.path();
            let Some(uuid) = uuid_from_name(&path) else { continue };
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let Some(list) = chunks(&bytes) else { continue };
            let Some((name, data)) = list.first() else { continue };
            if name == kind {
                let title = texts(data, 1).into_iter().next().unwrap_or_default();
                found.push(Entry { name: title, uuid, path });
            }
        }
    }
    found.sort_by_key(|e| e.name.trim().to_lowercase());
    Ok(found)
}
