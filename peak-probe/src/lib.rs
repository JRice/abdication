//! Shared pieces for talking to a Novation Peak over USB MIDI: finding its ports,
//! sending CC / 14-bit CC / NRPN edits, and reading and writing whole patches as SysEx.

pub mod log;
pub mod params;

use midir::{Ignore, MidiInput, MidiInputConnection, MidiInputPort, MidiOutput, MidiOutputConnection, MidiOutputPort};
use std::sync::mpsc::{self, Receiver};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub type Message = (Instant, Vec<u8>);

const PORT_HINT: &str = "peak";
pub const PATCH_LEN: usize = 527;
/// Product bytes from third-party notes, confirmed on Jeremy's Peak (Nov 2026).
pub const PEAK_HEADER: [u8; 8] = [0xF0, 0x00, 0x20, 0x29, 0x01, 0x10, 0x00, 0x7E];
pub const SUMMIT_HEADER: [u8; 8] = [0xF0, 0x00, 0x20, 0x29, 0x01, 0x11, 0x01, 0x33];
pub const CMD_CURRENT_PATCH: u8 = 0x40;
/// The Peak answers a current-patch request with command 0x00, which is also "replace current patch",
/// so a dump sent back unchanged restores the edit buffer.
pub const CMD_REPLACE_CURRENT: u8 = 0x00;
const COMMAND_INDEX: usize = 8;
const REPLY_TIMEOUT: Duration = Duration::from_millis(1500);

/// A current-patch request: header, command, then zeros up to the patch-data position.
pub fn patch_request(header: [u8; 8]) -> Vec<u8> {
    [&header[..], &[CMD_CURRENT_PATCH, 0, 0, 0, 0, 0, 0, 0, 0xF7]].concat()
}

// ---- ports ------------------------------------------------------------------

pub struct PortList<P> {
    pub ports: Vec<P>,
    pub names: Vec<String>,
}

impl<P: Clone> PortList<P> {
    /// First port whose name contains `hint` (case ignored), skipping bootloader ports.
    pub fn find(&self, hint: &str) -> Option<(P, String)> {
        let hint = hint.to_lowercase();
        self.ports.iter().zip(&self.names).find_map(|(port, name)| {
            let lower = name.to_lowercase();
            (lower.contains(&hint) && !lower.contains("bootloader")).then(|| (port.clone(), name.clone()))
        })
    }

    pub fn peak(&self) -> Option<(P, String)> {
        self.find(PORT_HINT)
    }
}

pub fn input_ports() -> Result<PortList<MidiInputPort>> {
    let midi = MidiInput::new("peak list")?;
    let ports = midi.ports();
    let names = ports.iter().map(|p| midi.port_name(p).unwrap_or_default()).collect();
    Ok(PortList { ports, names })
}

pub fn output_ports() -> Result<PortList<MidiOutputPort>> {
    let midi = MidiOutput::new("peak list")?;
    let ports = midi.ports();
    let names = ports.iter().map(|p| midi.port_name(p).unwrap_or_default()).collect();
    Ok(PortList { ports, names })
}

/// Opens an input that forwards every message (SysEx included) to the returned channel.
pub fn open_input(port: &MidiInputPort, client: &str) -> Result<(MidiInputConnection<()>, Receiver<Message>)> {
    let (tx, rx) = mpsc::channel();
    let mut midi = MidiInput::new(client)?;
    midi.ignore(Ignore::None);
    let conn = midi.connect(port, client, move |_, bytes, _| {
        let _ = tx.send((Instant::now(), bytes.to_vec()));
    }, ())?;
    Ok((conn, rx))
}

pub fn open_output(port: &MidiOutputPort, client: &str) -> Result<MidiOutputConnection> {
    Ok(MidiOutput::new(client)?.connect(port, client)?)
}

// ---- the synth ----------------------------------------------------------------

/// A two-way connection to the Peak on MIDI channel 1.
pub struct Peak {
    out: MidiOutputConnection,
    rx: Receiver<Message>,
    _input: MidiInputConnection<()>,
}

impl Peak {
    pub fn connect() -> Result<Self> {
        let (in_port, _) = input_ports()?.peak().ok_or("no Peak input port")?;
        let (out_port, _) = output_ports()?.peak().ok_or("no Peak output port")?;
        let (input, rx) = open_input(&in_port, "peak in")?;
        let out = open_output(&out_port, "peak out")?;
        Ok(Self { out, rx, _input: input })
    }

    pub fn from_parts(out: MidiOutputConnection, input: MidiInputConnection<()>, rx: Receiver<Message>) -> Self {
        Self { out, rx, _input: input }
    }

    pub fn incoming(&self) -> &Receiver<Message> {
        &self.rx
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<()> {
        Ok(self.out.send(bytes)?)
    }

    pub fn cc(&mut self, number: u8, value: u8) -> Result<()> {
        self.send(&[0xB0, number, value])
    }

    /// The Peak's 8-bit controls: MSB on `number`, the low bit as 0 or 64 on `number + 32`.
    pub fn cc14(&mut self, number: u8, value: u8) -> Result<()> {
        self.cc(number, value >> 1)?;
        self.cc(number + 32, (value & 1) << 6)
    }

    pub fn nrpn(&mut self, msb: u8, lsb: u8, value: u8) -> Result<()> {
        self.cc(99, msb)?;
        self.cc(98, lsb)?;
        self.cc(6, value)
    }

    pub fn drain(&self) {
        while self.rx.try_recv().is_ok() {}
    }

    /// Sends `request` and waits for a full patch dump in reply.
    pub fn request_patch_with(&mut self, request: &[u8]) -> Result<Option<Vec<u8>>> {
        self.drain();
        self.send(request)?;
        let deadline = Instant::now() + REPLY_TIMEOUT;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            match self.rx.recv_timeout(left) {
                Ok((_, bytes)) if is_patch(&bytes) => return Ok(Some(bytes)),
                Ok(_) => continue,
                Err(_) => break,
            }
        }
        Ok(None)
    }

    pub fn request_patch(&mut self) -> Result<Vec<u8>> {
        self.request_patch_with(&patch_request(PEAK_HEADER))?
            .ok_or_else(|| "the Peak did not answer the patch request".into())
    }

    /// Replaces the sounding patch (the edit buffer) without storing it.
    pub fn replace_current(&mut self, patch: &[u8]) -> Result<()> {
        let mut message = patch.to_vec();
        message[COMMAND_INDEX] = CMD_REPLACE_CURRENT;
        self.send(&message)
    }

    /// Short pause so the Peak finishes applying what it was just sent.
    pub fn settle(&self, ms: u64) {
        sleep(Duration::from_millis(ms));
    }
}

pub fn is_patch(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xF0, 0x00, 0x20, 0x29]) && bytes.len() >= 64
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

pub fn printable(b: u8) -> char {
    if (0x20..0x7F).contains(&b) { b as char } else { '.' }
}
