//! The mask picker: a grid of every oscillator mask's waveform, sixteen to a row (the masks
//! fall into families of sixteen), eight rows at a time, with tabs for the four quarters of
//! 0-511 (the quarters the Mask's own CCs use). Pure geometry, so it can be tested without a
//! window.

use super::geometry::{Rect, WIDTH};

pub const COLUMNS: usize = 16;
pub const VISIBLE_ROWS: usize = 8;
const ROWS: usize = 512 / COLUMNS;
const MAX_TOP: usize = ROWS - VISIBLE_ROWS;
const ROWS_PER_QUARTER: usize = 128 / COLUMNS;
const CELL: (f32, f32) = (64.0, 44.0);
pub const ICON_H: f32 = 30.0;
const GAP: f32 = 6.0;
const MARGIN: f32 = 16.0;
const HEADER: f32 = 64.0;
const ROW_LABEL: f32 = 44.0;
const TAB: (f32, f32) = (104.0, 24.0);

const W: f32 = 2.0 * MARGIN + ROW_LABEL + COLUMNS as f32 * (CELL.0 + GAP) - GAP;
const H: f32 = HEADER + VISIBLE_ROWS as f32 * (CELL.1 + GAP) - GAP + MARGIN;

pub enum Hit {
    Mask(i16),
    /// A quarter's tab: the row to scroll to.
    Tab(usize),
    Inside,
    Outside,
}

/// An open picker for one oscillator.
pub struct Picker {
    pub osc: usize,
    pub top_row: usize,
    pub hover: Option<i16>,
}

impl Picker {
    /// Opens scrolled so the current mask's row is near the top.
    pub fn open(osc: usize, current: i16) -> Self {
        let row = current.clamp(0, 511) as usize / COLUMNS;
        Self { osc, top_row: row.saturating_sub(2).min(MAX_TOP), hover: None }
    }

    pub fn frame() -> Rect {
        Rect::new((WIDTH - W) / 2.0, 88.0, W, H)
    }

    pub fn scroll(&mut self, rows: i32) {
        self.top_row = (self.top_row as i32 + rows).clamp(0, MAX_TOP as i32) as usize;
    }

    /// The four quarter tabs: (first mask, rect, first row).
    pub fn tabs() -> [(i16, Rect, usize); 4] {
        let f = Self::frame();
        std::array::from_fn(|q| {
            let x = f.right() - MARGIN - (4 - q) as f32 * (TAB.0 + GAP) + GAP;
            ((q * 128) as i16, Rect::new(x, f.y + MARGIN, TAB.0, TAB.1), q * ROWS_PER_QUARTER)
        })
    }

    /// The quarter (0-3) the middle of the visible rows falls in.
    pub fn quarter(&self) -> usize {
        (self.top_row + VISIBLE_ROWS / 2) / ROWS_PER_QUARTER
    }

    /// The visible rows: (first mask of the row, where its label goes).
    pub fn rows(&self) -> impl Iterator<Item = (i16, f32, f32)> + '_ {
        let f = Self::frame();
        (0..VISIBLE_ROWS).map(move |r| {
            let y = f.y + HEADER + r as f32 * (CELL.1 + GAP);
            (((self.top_row + r) * COLUMNS) as i16, f.x + MARGIN, y + ICON_H / 2.0 + 4.0)
        })
    }

    /// Every visible mask and its cell.
    pub fn cells(&self) -> impl Iterator<Item = (i16, Rect)> + '_ {
        let f = Self::frame();
        (0..VISIBLE_ROWS * COLUMNS).map(move |i| {
            let (r, c) = (i / COLUMNS, i % COLUMNS);
            let x = f.x + MARGIN + ROW_LABEL + c as f32 * (CELL.0 + GAP);
            let y = f.y + HEADER + r as f32 * (CELL.1 + GAP);
            (((self.top_row + r) * COLUMNS + c) as i16, Rect::new(x, y, CELL.0, CELL.1))
        })
    }

    pub fn hit(&self, x: f32, y: f32) -> Hit {
        if let Some((_, _, row)) = Self::tabs().into_iter().find(|t| t.1.contains(x, y)) {
            return Hit::Tab(row);
        }
        if let Some((mask, _)) = self.cells().find(|c| c.1.contains(x, y)) {
            return Hit::Mask(mask);
        }
        if Self::frame().contains(x, y) { Hit::Inside } else { Hit::Outside }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::geometry::HEIGHT;

    #[test]
    fn fits_on_the_panel() {
        let f = Picker::frame();
        assert!(f.x > 0.0 && f.right() < WIDTH && f.bottom() < HEIGHT - 30.0);
        for c in Picker::open(0, 0).cells() {
            assert!(c.1.x >= f.x && c.1.right() <= f.right() && c.1.bottom() <= f.bottom());
        }
    }

    #[test]
    fn opens_near_the_current_mask_and_scrolls_within_range() {
        let mut p = Picker::open(1, 137);
        assert!(p.cells().any(|(m, _)| m == 137));
        p.scroll(100);
        assert_eq!(p.cells().last().unwrap().0, 511);
        p.scroll(-100);
        assert_eq!(p.cells().next().unwrap().0, 0);
        assert!(Picker::open(0, 511).cells().any(|(m, _)| m == 511));
    }

    #[test]
    fn hits() {
        let p = Picker::open(0, 0);
        let (mask, cell) = p.cells().nth(17).unwrap();
        assert!(matches!(p.hit(cell.x + 5.0, cell.y + 5.0), Hit::Mask(m) if m == mask));
        let (_, tab, row) = Picker::tabs()[2];
        assert_eq!(row, 16);
        assert!(matches!(p.hit(tab.x + 3.0, tab.y + 3.0), Hit::Tab(16)));
        assert!(matches!(p.hit(1.0, 1.0), Hit::Outside));
    }
}
