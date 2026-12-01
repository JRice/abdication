//! Conversions between Rust strings and the VST3 API's fixed-size UTF-16 and C strings.

use std::ffi::c_char;

/// Reads a null-terminated UTF-16 buffer (a `String128`, say).
pub fn from_utf16(text: &[u16]) -> String {
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}

/// Reads a null-terminated C string from a fixed-size array (a class name, say).
pub fn from_c(text: &[c_char]) -> String {
    let bytes: Vec<u8> = text.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Writes `text` into a UTF-16 buffer, truncating to fit and always null-terminating.
pub fn write_utf16(buffer: &mut [u16], text: &str) {
    let Some(room) = buffer.len().checked_sub(1) else { return };
    let mut written = 0;
    for unit in text.encode_utf16().take(room) {
        buffer[written] = unit;
        written += 1;
    }
    buffer[written] = 0;
}

/// A 16-byte class or interface ID as bytes, whichever signedness it is stored in.
pub fn guid_bytes(id: &[c_char; 16]) -> [u8; 16] {
    id.map(|b| b as u8)
}

pub fn guid_hex(id: &[c_char; 16]) -> String {
    guid_bytes(id).iter().map(|b| format!("{b:02X}")).collect()
}

/// Up to `limit` bytes as hex, then the same bytes as printable ASCII.
pub fn hex_and_ascii(bytes: &[u8], limit: usize) -> String {
    let shown = &bytes[..bytes.len().min(limit)];
    let hex: Vec<String> = shown.iter().map(|b| format!("{b:02X}")).collect();
    let ascii: String = shown.iter().map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '.' }).collect();
    let more = if bytes.len() > limit { " …" } else { "" };
    format!("{}{more}  |{ascii}|", hex.join(" "))
}
