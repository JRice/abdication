//! The Peak's parameters as peak-params.csv lists them: how each is sent (CC, 8-bit CC pair
//! or NRPN) and its range. Shared by peak-map (which learns where they live in the dump) and
//! peak-capture (which sets them by name).

use crate::{Peak, Result};

pub const PARAMS_CSV: &str = include_str!("../peak-params.csv");

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Cc(u8),
    Cc14(u8),
    Nrpn(u8, u8),
}

#[derive(Clone, Debug)]
pub struct Param {
    pub section: String,
    pub name: String,
    pub kind: Kind,
    pub min: u8,
    pub max: u8,
}

impl Kind {
    pub fn parse(kind: &str, number: &str) -> Option<Self> {
        match kind {
            "cc" => Some(Kind::Cc(number.parse().ok()?)),
            "cc14" => Some(Kind::Cc14(number.parse().ok()?)),
            "nrpn" => {
                let (msb, lsb) = number.split_once(':')?;
                Some(Kind::Nrpn(msb.parse().ok()?, lsb.parse().ok()?))
            }
            _ => None,
        }
    }

    pub fn label(self) -> String {
        match self {
            Kind::Cc(n) => format!("cc,{n}"),
            Kind::Cc14(n) => format!("cc14,{n}"),
            Kind::Nrpn(m, l) => format!("nrpn,{m}:{l}"),
        }
    }

    pub fn apply(self, peak: &mut Peak, value: u8) -> Result<()> {
        match self {
            Kind::Cc(n) => peak.cc(n, value),
            Kind::Cc14(n) => peak.cc14(n, value),
            Kind::Nrpn(m, l) => peak.nrpn(m, l, value),
        }
    }
}

/// Every parameter in peak-params.csv, in its order.
pub fn load() -> Vec<Param> {
    PARAMS_CSV
        .lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            Some(Param {
                section: f.first()?.to_string(),
                name: f.get(1)?.to_string(),
                kind: Kind::parse(f.get(2)?, f.get(3)?)?,
                min: f.get(4)?.parse().ok()?,
                max: f.get(5)?.parse().ok()?,
            })
        })
        .collect()
}

/// The 16 mod-matrix slots' fields (NRPN MSB is the slot), which the CSV leaves out.
pub const MOD_SLOTS: u8 = 16;
pub const MOD_DEPTH_LSB: u8 = 2;

pub fn mod_matrix() -> impl Iterator<Item = Param> {
    let fields = [("Source 1", 0, 16), ("Source 2", 1, 16), ("Depth", MOD_DEPTH_LSB, 127), ("Destination", 3, 36)];
    (1..=MOD_SLOTS).flat_map(move |slot| {
        fields.into_iter().map(move |(field, lsb, max)| Param {
            section: "Mod Matrix".into(),
            name: format!("Slot {slot} {field}"),
            kind: Kind::Nrpn(slot, lsb),
            min: 0,
            max,
        })
    })
}
