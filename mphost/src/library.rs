//! multi/poly native's sound library: one file per object under its Database\Data folder,
//! each a "Korg" container: the magic, a little-endian header length, a protobuf header
//! naming the chunks (field 2: {1: name, …}), then each chunk as a little-endian length and
//! its bytes. The first chunk is the object itself (a "Program", the same protobuf a
//! Performance keeps in a layer's slot; a "WaveTable", 64 frames of 2048 float samples); an
//! "ObjectInfo" chunk names it (field 2). Files are named by their object's UUID.

use crate::perf::{payloads, texts};
use crate::Result;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const MAGIC: &[u8] = b"Korg";
/// A wavetable's shape: frames of one cycle each.
pub const FRAMES: usize = 64;
pub const FRAME_LEN: usize = 2048;
/// The table a Digital oscillator plays when its saved table id is all zeros ("Basic 1").
pub const DEFAULT_WAVETABLE: [u8; 16] = [0xbf, 0x82, 0x20, 0x9a, 0xa5, 0x12, 0x11, 0xea, 0x91, 0xcc, 0x3c, 0x15, 0xc2, 0xeb, 0x0a, 0x14];

/// Where the library lives for all users on Windows.
pub fn default_folder() -> PathBuf {
    let public = std::env::var_os("PUBLIC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"));
    public.join(r"Documents\KORG\multipoly native\System\Internal\Database\Data")
}

fn u32_at(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// The chunk names a container's header lists, in order.
fn chunk_names(header: &[u8]) -> Vec<String> {
    payloads(header, 2).iter().map(|c| texts(c, 1).into_iter().next().unwrap_or_default()).collect()
}

/// The chunks of a container, by name, in order.
pub fn chunks(bytes: &[u8]) -> Option<Vec<(String, &[u8])>> {
    if !bytes.starts_with(MAGIC) {
        return None;
    }
    let header_len = u32_at(bytes, 4)?;
    let header = bytes.get(8..8 + header_len)?;
    let mut at = 8 + header_len;
    let mut out = Vec::new();
    for name in chunk_names(header) {
        let length = u32_at(bytes, at)?;
        out.push((name, bytes.get(at + 4..at + 4 + length)?));
        at += 4 + length;
    }
    Some(out)
}

/// One chunk of a container file, read without reading the others: the object's kind (its
/// first chunk's name) and the bytes of the chunk named `wanted`, if it has one.
fn read_chunk(path: &Path, wanted: &str) -> Option<(String, Vec<u8>)> {
    let mut file = File::open(path).ok()?;
    let mut head = [0u8; 8];
    file.read_exact(&mut head).ok()?;
    if &head[..4] != MAGIC {
        return None;
    }
    let mut header = vec![0u8; u32_at(&head, 4)?];
    file.read_exact(&mut header).ok()?;
    let names = chunk_names(&header);
    let kind = names.first()?.clone();
    for name in names {
        let mut len = [0u8; 4];
        file.read_exact(&mut len).ok()?;
        let length = u32::from_le_bytes(len) as usize;
        if name == wanted {
            let mut data = vec![0u8; length];
            file.read_exact(&mut data).ok()?;
            return Some((kind, data));
        }
        file.seek(SeekFrom::Current(length as i64)).ok()?;
    }
    Some((kind, Vec::new()))
}

#[derive(Clone, Debug)]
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

    /// A WaveTable's samples: FRAMES frames of FRAME_LEN, one after another.
    pub fn samples(&self) -> Result<Vec<f32>> {
        let data = self.data()?;
        if data.len() != FRAMES * FRAME_LEN * 4 {
            return Err(format!("\"{}\" isn't a 64 × 2048 wavetable ({} bytes)", self.name, data.len()).into());
        }
        Ok(data.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect())
    }
}

fn uuid_from_name(path: &Path) -> Option<[u8; 16]> {
    let hex: String = path.file_name()?.to_str()?.chars().filter(|c| *c != '-').collect();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok()).collect::<Option<_>>()?;
    bytes.try_into().ok()
}

/// Every object of `kind` ("Program", "Performance", "WaveTable"…) in the library, by name
/// (from its ObjectInfo). Reads only the headers and the ObjectInfo chunks.
pub fn scan(folder: &Path, kind: &str) -> Result<Vec<Entry>> {
    let mut found = Vec::new();
    for bucket in std::fs::read_dir(folder).map_err(|e| format!("can't read {}: {e}", folder.display()))?.flatten() {
        for file in std::fs::read_dir(bucket.path()).into_iter().flatten().flatten() {
            let path = file.path();
            let Some(uuid) = uuid_from_name(&path) else { continue };
            let Some((object_kind, info)) = read_chunk(&path, "ObjectInfo") else { continue };
            if object_kind == kind {
                let name = texts(&info, 2).into_iter().next().unwrap_or_default();
                found.push(Entry { name, uuid, path });
            }
        }
    }
    found.sort_by_key(|e| e.name.trim().to_lowercase());
    Ok(found)
}
