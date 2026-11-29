//! Console-and-file reporting and a decoded MIDI listener, shared by the probe tools.

use crate::{hex, Message, Result};
use std::fs::File;
use std::io::Write;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// Prints to the console and to the report file at once.
pub struct Report(File);

impl Report {
    pub fn create(path: &str) -> Result<Self> {
        Ok(Self(File::create(path)?))
    }

    pub fn line(&mut self, text: impl AsRef<str>) {
        println!("{}", text.as_ref());
        let _ = writeln!(self.0, "{}", text.as_ref());
    }
    pub fn heading(&mut self, title: &str) {
        self.line("");
        self.line(format!("== {title} =="));
    }
}

pub fn list_ports(report: &mut Report, label: &str, names: &[String]) {
    report.line(format!("{label}:"));
    for (i, name) in names.iter().enumerate() {
        report.line(format!("  [{i}] {name}"));
    }
}

/// Logs every incoming message for `duration`, decoded, leaving out clock and active sensing.
pub fn listen(report: &mut Report, incoming: &Receiver<Message>, duration: Duration) {
    let start = Instant::now();
    let mut nrpn = NrpnTracker::default();
    let mut skipped_realtime = 0usize;

    while let Some(left) = (start + duration).checked_duration_since(Instant::now()) {
        let Ok((at, bytes)) = incoming.recv_timeout(left) else { break };
        if matches!(bytes.first(), Some(0xF8 | 0xFE)) {
            skipped_realtime += 1; // clock / active sensing would drown the log
            continue;
        }
        let ms = at.duration_since(start).as_millis();
        let decoded = describe(&bytes, &mut nrpn);
        report.line(format!("{ms:>7} ms  {:<24} {decoded}", hex(&bytes[..bytes.len().min(8)])));
    }
    if skipped_realtime > 0 {
        report.line(format!("({skipped_realtime} clock/active-sensing messages not shown)"));
    }
}

/// Assembles NRPN numbers and values from the CC 99/98/6/38 sequence, per channel.
#[derive(Default)]
pub struct NrpnTracker {
    param: [(u8, u8); 16],
    msb: [u8; 16],
}

pub fn describe(bytes: &[u8], nrpn: &mut NrpnTracker) -> String {
    let status = bytes[0];
    let ch = (status & 0x0F) as usize;
    let data = |i: usize| bytes.get(i).copied().unwrap_or(0);
    match status & 0xF0 {
        0xB0 => {
            let (num, val) = (data(1), data(2));
            match num {
                99 => { nrpn.param[ch].0 = val; format!("ch{} NRPN MSB {val}", ch + 1) }
                98 => { nrpn.param[ch].1 = val; format!("ch{} NRPN LSB {val}", ch + 1) }
                6 => {
                    nrpn.msb[ch] = val;
                    let (m, l) = nrpn.param[ch];
                    format!("ch{} NRPN {m}:{l} = {val} (data MSB)", ch + 1)
                }
                38 => {
                    let (m, l) = nrpn.param[ch];
                    let full = (nrpn.msb[ch] as u16) << 7 | val as u16;
                    format!("ch{} NRPN {m}:{l} = {} / 14-bit {full}", ch + 1, nrpn.msb[ch])
                }
                _ => format!("ch{} CC {num} = {val}", ch + 1),
            }
        }
        0x90 if data(2) > 0 => format!("ch{} note on {} vel {}", ch + 1, data(1), data(2)),
        0x80 | 0x90 => format!("ch{} note off {}", ch + 1, data(1)),
        0xC0 => format!("ch{} program {}", ch + 1, data(1)),
        0xE0 => format!("ch{} pitch bend {}", ch + 1, (data(2) as u16) << 7 | data(1) as u16),
        0xD0 => format!("ch{} aftertouch {}", ch + 1, data(1)),
        0xF0 if status == 0xF0 => format!("SysEx, {} bytes", bytes.len()),
        _ => "other".into(),
    }
}
