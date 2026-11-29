//! The waveform of every oscillator mask, as recorded from Jeremy's Mask1EX by mask-capture
//! and turned into a table by mask-probe/analysis/analyse_capture.py.
//!
//! A mask repeats over 2^(top bit - 4) cycles of the note: masks below 16 sound octaves above
//! it, mask 31 is a sine at its pitch, and masks from 256 up take sixteen note cycles to come
//! round, which is why they gate rhythmically on low notes.

const MASKS: usize = 512;
pub const COLUMNS: usize = 256;
static TABLE: &[u8] = include_bytes!("../../assets/masks.bin");
const CAPTURED: u8 = 1;
const SILENT: u8 = 2;

pub enum Shape {
    /// Per display column, the lowest and highest point of one repeat (-127..127).
    Captured(Vec<[i8; 2]>),
    Silent,
    NotCaptured,
}

pub fn shape(mask: i16) -> Shape {
    let Ok(mask) = usize::try_from(mask) else { return Shape::NotCaptured };
    if mask >= MASKS || TABLE.len() != MASKS * (1 + COLUMNS * 2) {
        return Shape::NotCaptured;
    }
    match TABLE[mask] {
        CAPTURED => {
            let start = MASKS + mask * COLUMNS * 2;
            let pairs = TABLE[start..start + COLUMNS * 2].chunks_exact(2).map(|p| [p[0] as i8, p[1] as i8]);
            Shape::Captured(pairs.collect())
        }
        SILENT => Shape::Silent,
        _ => Shape::NotCaptured,
    }
}

/// The mask's outline squeezed into `n` columns (each the lowest and highest of the columns
/// it covers), for small pictures. None unless the mask was captured.
pub fn narrowed(mask: i16, n: usize) -> Option<Vec<[i8; 2]>> {
    let Shape::Captured(columns) = shape(mask) else { return None };
    let per = (COLUMNS / n.max(1)).max(1);
    let merge = |part: &[[i8; 2]]| part.iter().fold([i8::MAX, i8::MIN], |[lo, hi], [a, b]| [lo.min(*a), hi.max(*b)]);
    Some(columns.chunks(per).map(merge).collect())
}

/// How the mask's repeat compares with the note: "sounds 2 octaves up", "one repeat = 8 note cycles".
pub fn span(mask: i16) -> String {
    let top = (mask.max(1) as u16).ilog2() as i32 - 4;
    match top {
        0 => "repeats once per note cycle".into(),
        t if t < 0 => format!("sounds {} octave{} up", -t, if t == -1 { "" } else { "s" }),
        t => format!("one repeat = {} note cycles", 1 << t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_the_shape_the_code_expects() {
        assert_eq!(TABLE.len(), MASKS * (1 + COLUMNS * 2));
        let Shape::Captured(sine) = shape(31) else { panic!("mask 31 was captured") };
        let (low, high) = sine.iter().fold((0, 0), |(l, h), [a, b]| (l.min(*a), h.max(*b)));
        assert!(low < -100 && high > 100, "scaled to its peak");
    }

    #[test]
    fn spans() {
        assert_eq!(span(7), "sounds 2 octaves up");
        assert_eq!(span(31), "repeats once per note cycle");
        assert_eq!(span(137), "one repeat = 8 note cycles");
        assert_eq!(span(511), "one repeat = 16 note cycles");
    }
}
