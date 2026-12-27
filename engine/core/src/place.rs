//! How a glyph of another font comes into the cell of the new one.
use crate::outline::{Bounds, Move};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit {
    /// As large as the box allows, without changing the shape.
    Fit,
    /// Like `Fit`, but never larger than drawn.
    Shrink,
    /// Exactly the box, also when that changes the shape. For signs that must touch their neighbours.
    Fill,
    /// The size of the letters, on the same line; only what is too wide gets narrower. For writing systems.
    Letters,
    /// As drawn, in the units of the new font.
    Keep,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub fit: Fit,
    /// 1, 2, or 0: two cells for everything that is clearly wider than one.
    pub cells: u8,
    /// One size for the whole group, so that its signs keep their sizes among each other.
    pub together: bool,
    /// How far a sign reaches over the edges of its box, as a part of the cell.
    pub overlap: f32,
    /// Free room at each edge, as a part of the cell.
    pub margin: f32,
    /// -1 left, 0 middle, 1 right.
    pub across: i8,
    /// -1 bottom, 0 middle, 1 top, 2 on the line of the letters.
    pub upright: i8,
    pub scale: f32,
    /// Moves, as a part of the size of the letters (em).
    pub right: f32,
    pub up: f32,
}
impl Default for Rule {
    fn default() -> Rule {
        Rule { fit: Fit::Fit, cells: 1, together: false, overlap: 0.0, margin: 0.0, across: 0, upright: 0, scale: 1.0, right: 0.0, up: 0.0 }
    }
}
/// The cell of the new font.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub w: f32,
    pub top: f32,
    pub bottom: f32,
    pub upem: f32,
}
impl Rule {
    /// How many cells a glyph gets. `s`: the size of its units in the new font.
    pub fn wide(&self, c: Cell, b: Bounds, adv: f32, s: f32) -> f32 {
        match self.cells {
            0 => if adv.max(b.w()) * s > c.w * 1.3 { 2.0 } else { 1.0 },
            n => n as f32,
        }
    }
    /// `ink`: the corners of the glyph; `all`: the corners of the whole group, when it keeps together.
    pub fn place(&self, c: Cell, ink: Bounds, all: Option<Bounds>, adv: f32, s: f32, cells: f32) -> Move {
        let w = c.w * cells;
        let (l, r) = (c.w * (self.margin - self.overlap), w - c.w * (self.margin - self.overlap));
        let (lo, hi) = (c.bottom + c.w * (self.margin - self.overlap), c.top - c.w * (self.margin - self.overlap));
        let size = all.unwrap_or(ink);
        let (bw, bh) = (size.w().max(1.0), size.h().max(1.0));
        let (sx, sy) = match self.fit {
            Fit::Fill => ((r - l) / bw * self.scale, (hi - lo) / bh * self.scale),
            Fit::Fit | Fit::Shrink => {
                let k = ((r - l) / bw).min((hi - lo) / bh);
                let k = if self.fit == Fit::Shrink { k.min(s) } else { k } * self.scale;
                (k, k)
            }
            Fit::Letters => { let k = s * self.scale; (k.min(w * 0.98 / ink.w().max(1.0)), k) }
            Fit::Keep => (s * self.scale, s * self.scale),
        };
        let dx = match self.fit {
            Fit::Keep => 0.0,
            Fit::Letters => {
                // The drawn width in the middle of the cells, the ink never outside.
                let d = (w - adv * sx) / 2.0;
                let (a, b) = (-ink.x0 * sx, w - ink.x1 * sx);
                d.max(a.min(b)).min(a.max(b))
            }
            _ => match self.across { -1 => l - ink.x0 * sx, 1 => r - ink.x1 * sx, _ => (l + r) / 2.0 - (ink.x0 + ink.x1) / 2.0 * sx },
        };
        let dy = match (self.fit, self.upright) {
            (Fit::Keep | Fit::Letters, _) | (_, 2) => 0.0,
            (_, -1) => lo - size.y0 * sy,
            (_, 1) => hi - size.y1 * sy,
            _ => (lo + hi) / 2.0 - (size.y0 + size.y1) / 2.0 * sy,
        };
        Move { sx, sy, skew: 0.0, dx: dx + self.right * c.upem, dy: dy + self.up * c.upem }
    }
}
