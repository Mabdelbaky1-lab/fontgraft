//! The size rules of the best known icon collection, so that icons look here as people know them: which icons share one size,
//! which reach over the edge, which fill the whole cell. Read from its public description of 21 August 2026 (MIT, Ryan L McIntyre).
use crate::outline::{Bounds, Move};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Every icon stays inside one cell.
    Mono,
    /// Icons are as wide as two cells when there is room; the font itself still counts one.
    Normal,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rule {
    side: u8,
    middle: bool,
    fill: bool,
    /// Uses the full height of the line, not the smaller one of the icons.
    high: bool,
    one: bool,
    two: bool,
    /// May also grow.
    grow: bool,
    over: f32,
    ratio: f32,
    pad: f32,
    /// A sign that the letters already have stays.
    keep: bool,
}
const PLAIN: Rule = Rule { side: b'c', middle: true, fill: false, high: false, one: false, two: false, grow: false, over: 0.0, ratio: 0.0, pad: 0.0, keep: false };
fn rule(c: u32) -> Rule {
    let edge = |right: bool, over: f32, ratio: f32| Rule { side: if right { b'r' } else { b'l' }, fill: true, high: true, over, ratio, ..PLAIN };
    let wide = |right: bool, over: f32, ratio: f32| Rule { two: true, ..edge(right, over, ratio) };
    match c {
        0xE0B0 | 0xE0B2 => edge(c == 0xE0B2, 0.06, 0.7),
        0xE0B1 | 0xE0B3 => edge(c == 0xE0B3, 0.0, 0.7),
        0xE0B4 | 0xE0B6 => edge(c == 0xE0B6, 0.06, 0.59),
        0xE0B5 | 0xE0B7 => edge(c == 0xE0B7, 0.0, 0.5),
        0xE0B8 | 0xE0BC | 0xE0BA | 0xE0BE => edge(c & 2 != 0, 0.05, 0.0),
        0xE0B9 | 0xE0BD | 0xE0BB | 0xE0BF => edge(c & 2 != 0, 0.0, 0.0),
        0xE0C0 | 0xE0C2 => wide(c == 0xE0C2, 0.05, 0.0),
        0xE0C1 | 0xE0C3 => wide(c == 0xE0C3, 0.0, 0.0),
        0xE0C4 | 0xE0C5 => wide(c == 0xE0C5, -0.03, 0.86),
        0xE0C6 | 0xE0C7 => wide(c == 0xE0C7, -0.03, 0.78),
        0xE0C8 | 0xE0CA => wide(c == 0xE0CA, 0.05, 0.0),
        0xE0CC => wide(false, 0.02, 0.85),
        0xE0CD => wide(false, 0.0, 0.865),
        0xE0CE | 0xE0D0 | 0xE0D1 => Rule { side: b'l', high: true, ..PLAIN },
        0xE0CF => Rule { high: true, ..PLAIN },
        0xE0D2 | 0xE0D4 => edge(c == 0xE0D4, 0.02, 0.7),
        0xE0D6 | 0xE0D7 => edge(c == 0xE0D7, 0.05, 0.7),
        0xE0A0..=0xE0D7 => Rule { high: true, one: true, ..PLAIN },
        0x2630 => Rule { one: true, grow: true, over: -0.10, keep: true, ..PLAIN },
        0xF0DC..=0xF0DE => Rule { middle: false, ..PLAIN },
        0x276C..=0x2771 => Rule { high: true, one: true, grow: true, pad: 0.3, keep: true, ..PLAIN },
        0x2500..=0x259F => Rule { fill: true, high: true, over: 0.02, keep: true, ..PLAIN },
        0xEE00 | 0xEE03 | 0xEE02 | 0xEE05 => Rule { keep: true, ..edge(c == 0xEE00 || c == 0xEE03, 0.05, 0.0) },
        0xEE01 | 0xEE04 => Rule { fill: true, high: true, over: 0.10, keep: true, ..PLAIN },
        0xEE06..=0xEE0B => Rule { high: true, one: true, grow: true, over: -0.03, keep: true, ..PLAIN },
        _ => PLAIN,
    }
}
pub fn keeps(c: u32) -> bool {
    rule(c).keep
}
/// Groups: icons that share one size. The flag: also their place from left to right.
type Group = (bool, &'static [(u32, u32)]);
const GROUPS: &[Group] = &[
    (true, &[(0x2500, 0x2570), (0x2574, 0x257F)]), (true, &[(0x2571, 0x2573)]), (true, &[(0x2580, 0x259F)]), (true, &[(0x276C, 0x2771)]),
    (true, &[(0xEE00, 0xEE05)]), (true, &[(0xEE06, 0xEE0B)]),
    (true, &[(0xEA61, 0xEA61), (0xEB13, 0xEB13)]), (true, &[(0xEAB4, 0xEAB7)]), (true, &[(0xEA7D, 0xEA7D), (0xEA99, 0xEAA1), (0xEBCB, 0xEBCB)]),
    (true, &[(0xEAA2, 0xEAA2), (0xEB9A, 0xEB9A), (0xEC08, 0xEC09)]), (true, &[(0xEAD4, 0xEAD6)]), (true, &[(0xEB43, 0xEB43), (0xEC0B, 0xEC0C)]),
    (true, &[(0xEB6E, 0xEB71)]), (true, &[(0xEB89, 0xEB8B), (0xEC07, 0xEC07)]), (true, &[(0xEBD5, 0xEBD7)]),
    (false, &[(0xF005, 0xF006), (0xF089, 0xF089)]), (false, &[(0xF026, 0xF028), (0xEEE8, 0xEEE8), (0xEFCF, 0xEFCF)]), (false, &[(0xF02B, 0xF02C)]), (false, &[(0xF031, 0xF035)]),
    (false, &[(0xF044, 0xF046)]), (false, &[(0xF048, 0xF052)]), (false, &[(0xF060, 0xF063)]), (false, &[(0xF053, 0xF054), (0xF077, 0xF078)]), (false, &[(0xF07D, 0xF07E)]),
    (false, &[(0xF0A4, 0xF0A7)]), (false, &[(0xF0D7, 0xF0DA), (0xF0DC, 0xF0DE)]), (false, &[(0xF100, 0xF107)]), (false, &[(0xF130, 0xF131)]), (false, &[(0xF141, 0xF142)]),
    (false, &[(0xF153, 0xF15A)]), (false, &[(0xF175, 0xF178)]), (false, &[(0xF182, 0xF183)]), (false, &[(0xF221, 0xF22D)]), (false, &[(0xF255, 0xF25B)]),
    (false, &[(0xF00DA, 0xF00DC), (0xF0F61, 0xF0F68)]), (false, &[(0xF013C, 0xF0143)]), (false, &[(0xF035D, 0xF0360)]),
    (false, &[(0xF0387, 0xF038D), (0xF0F71, 0xF0F72), (0xF0F74, 0xF0F77)]), (false, &[(0xF0504, 0xF0506)]), (false, &[(0xF0712, 0xF0716), (0xF0A6F, 0xF0A6F)]),
    (false, &[(0xF0718, 0xF071E)]), (false, &[(0xF0857, 0xF085C)]), (false, &[(0xF09DD, 0xF09DF), (0xF0A10, 0xF0A10), (0xF0A13, 0xF0A13), (0xF0A15, 0xF0A15), (0xF14DC, 0xF14DC), (0xF1554, 0xF1554)]),
    (false, &[(0xF0AEE, 0xF0B07)]), (false, &[(0xF0B39, 0xF0B42)]), (false, &[(0xF0BB5, 0xF0BBE)]), (false, &[(0xF1088, 0xF1091)]), (false, &[(0xF12AB, 0xF12B3)]),
    (false, &[(0xF13A2, 0xF13A9)]), (false, &[(0xF19B0, 0xF19B7)]), (false, &[(0xF1ABC, 0xF1AC0)]),
    (false, &[(0xF0210, 0xF0210), (0xF081D, 0xF081D), (0xF146C, 0xF1474), (0xF171D, 0xF171D), (0xF1A3A, 0xF1A3A)]),
];
/// The group of an icon: its number, and whether it also keeps its place from left to right.
pub fn group(c: u32) -> Option<(usize, bool)> {
    GROUPS.iter().position(|g| g.1.iter().any(|r| r.0 <= c && c <= r.1)).map(|i| (i, GROUPS[i].0))
}
pub fn members(g: usize) -> impl Iterator<Item = u32> {
    GROUPS[g].1.iter().flat_map(|r| r.0..=r.1)
}

pub struct Line {
    /// Width of the cell, lower and upper edge of the line, height of capitals, units.
    pub w: f32,
    pub bottom: f32,
    pub top: f32,
    pub cap: Option<f32>,
    pub em: f32,
}
/// `ink`: the corners of the icon; `all`: of its group. Both already in the units of the new font.
pub fn place(c: u32, kind: Kind, l: &Line, ink: Bounds, all: Option<(Bounds, bool)>) -> Move {
    let mut r = rule(c);
    let mono = kind == Kind::Mono;
    let h = l.top - l.bottom;
    if h * 1.8 < l.w * 2.0 {
        r.two = false;
    }
    let cells = if mono || r.one || (r.fill && !r.two) { 1.0 } else { 2.0 };
    let size = all.map_or(ink, |a| a.0);
    let (w, bh) = (size.w().max(1.0), size.h().max(1.0));
    let high = if !r.high && mono { l.cap.map_or(h, |c| (2.0 * c + h) / 3.0) } else { h };
    let tw = l.w * (cells + r.over);
    let th = high * (1.0 - r.pad) * if r.over != 0.0 { 1.0 + r.over.min(0.01) } else { 1.0 };
    let (mut sx, mut sy) = (tw / w, th / bh);
    if !r.fill {
        let mut s = sx.min(sy);
        if !mono && !r.grow && s > 1.0 && r.over == 0.0 {
            s = 1.0;
        }
        (sx, sy) = (s, s);
    }
    if r.ratio > 0.0 && w * sx / (bh * sy) > r.ratio {
        sx = r.ratio * bh * sy / w;
    }
    if sx != 1.0 {
        sx *= l.em / (l.em + 1.0);
    }
    if mono {
        sx = sx.min(l.w * (1.0 + r.over).max(1.0) / w);
    }
    let across = all.filter(|a| a.1).map_or(ink, |a| a.0);
    let mut dx = match r.side {
        b'l' => -across.x0 * sx - l.w * r.over,
        b'r' => cells * l.w + l.w * r.over - across.x1 * sx,
        _ => l.w * if r.two && !mono { 1.0 } else { 0.5 } - (across.x0 + across.x1) / 2.0 * sx,
    };
    if r.over == 0.0 {
        dx = dx.max(-across.x0 * sx);
    }
    let dy = if r.middle { (l.top + l.bottom) / 2.0 - (size.y0 + size.y1) / 2.0 * sy } else { 0.0 };
    Move { sx, sy, skew: 0.0, dx, dy }
}
