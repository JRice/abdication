//! The panel's background: thin contour lines of a made-up terrain with a few summits,
//! traced once with marching squares over a smooth height field.

use std::collections::HashMap;

use super::geometry::{HEIGHT, WIDTH};

const STEP: f32 = 12.0;
const LEVELS: usize = 22;
/// Every fifth line is an index contour, drawn a little heavier.
pub const INDEX_EVERY: usize = 5;

/// One traced line and whether it's an index contour.
pub struct Line {
    pub points: Vec<(f32, f32)>,
    pub index: bool,
}

fn height(x: f32, y: f32) -> f32 {
    const PEAKS: [(f32, f32, f32, f32); 5] =
        [(1460.0, 300.0, 1.0, 330.0), (520.0, 640.0, 0.75, 380.0), (980.0, 180.0, 0.55, 260.0), (1820.0, 820.0, 0.5, 300.0), (120.0, 120.0, 0.4, 240.0)];
    let hills: f32 = PEAKS.iter().map(|&(px, py, a, s)| a * (-((x - px).powi(2) + (y - py).powi(2)) / (2.0 * s * s)).exp()).sum();
    hills + 0.06 * (x / 170.0 + y / 230.0).sin() + 0.04 * (x / 95.0 - y / 130.0 + 1.7).sin() + 0.03 * (y / 60.0 + x / 310.0).cos()
}

type Key = (i32, i32);

fn key(p: (f32, f32)) -> Key {
    ((p.0 * 100.0).round() as i32, (p.1 * 100.0).round() as i32)
}

/// The crossings of `level` in each grid cell, as segments.
fn segments(field: &[Vec<f32>], level: f32) -> Vec<((f32, f32), (f32, f32))> {
    let mut out = Vec::new();
    for j in 0..field.len() - 1 {
        for i in 0..field[0].len() - 1 {
            let (x0, y0) = (i as f32 * STEP, j as f32 * STEP);
            let v = [field[j][i], field[j][i + 1], field[j + 1][i + 1], field[j + 1][i]];
            let corners = [(x0, y0), (x0 + STEP, y0), (x0 + STEP, y0 + STEP), (x0, y0 + STEP)];
            let mut pts = Vec::with_capacity(4);
            for k in 0..4 {
                let (a, b) = (v[k], v[(k + 1) % 4]);
                if (a < level) != (b < level) {
                    let t = (level - a) / (b - a);
                    let ((ax, ay), (bx, by)) = (corners[k], corners[(k + 1) % 4]);
                    pts.push((ax + t * (bx - ax), ay + t * (by - ay)));
                }
            }
            for pair in pts.chunks_exact(2) {
                out.push((pair[0], pair[1]));
            }
        }
    }
    out
}

/// Chains segments that share endpoints into polylines.
fn join(segs: Vec<((f32, f32), (f32, f32))>) -> Vec<Vec<(f32, f32)>> {
    let mut ends: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, (a, b)) in segs.iter().enumerate() {
        ends.entry(key(*a)).or_default().push(i);
        ends.entry(key(*b)).or_default().push(i);
    }
    let mut used = vec![false; segs.len()];
    let mut lines = Vec::new();
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut line = vec![segs[start].0, segs[start].1];
        // Grow from the tail, then from the head.
        for _ in 0..2 {
            loop {
                let tail = *line.last().unwrap();
                let next = ends.get(&key(tail)).and_then(|c| c.iter().copied().find(|&i| !used[i]));
                let Some(i) = next else { break };
                used[i] = true;
                let (a, b) = segs[i];
                line.push(if key(a) == key(tail) { b } else { a });
            }
            line.reverse();
        }
        if line.len() > 2 {
            lines.push(line);
        }
    }
    lines
}

pub fn lines() -> Vec<Line> {
    let (nx, ny) = ((WIDTH / STEP) as usize + 1, (HEIGHT / STEP) as usize + 1);
    let field: Vec<Vec<f32>> = (0..ny).map(|j| (0..nx).map(|i| height(i as f32 * STEP, j as f32 * STEP)).collect()).collect();
    let lo = field.iter().flatten().copied().fold(f32::MAX, f32::min);
    let hi = field.iter().flatten().copied().fold(f32::MIN, f32::max);
    (1..LEVELS)
        .flat_map(|n| {
            let level = lo + (hi - lo) * n as f32 / LEVELS as f32;
            join(segments(&field, level)).into_iter().map(move |points| Line { points, index: n % INDEX_EVERY == 0 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn traces_a_terrain() {
        let lines = super::lines();
        assert!(lines.len() > 20, "{} lines", lines.len());
        assert!(lines.iter().any(|l| l.index));
        let points: usize = lines.iter().map(|l| l.points.len()).sum();
        assert!(points < 40_000, "{points} points is too many to draw each frame");
        for l in &lines {
            for &(x, y) in &l.points {
                assert!((0.0..=super::WIDTH).contains(&x) && (0.0..=super::HEIGHT).contains(&y));
            }
        }
    }
}
