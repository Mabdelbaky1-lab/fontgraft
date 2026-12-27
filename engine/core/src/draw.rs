//! Signs that the engine draws itself, exactly for the cell: lines and blocks for tables, the edges of a prompt, Braille dots, and the zero.
//! Nobody's licence is touched by them, and they fit without a gap at every line height.
use crate::cff::cubic;
use crate::outline::{Bounds, Outline, Pt};
use crate::place::Cell;

const LINES: &[u8] = b"1010 2020 0101 0202 ---- ---- ---- ---- ---- ---- ---- ---- 0011 0021 0012 0022 1001 2001 1002 2002 0110 0120 0210 0220 1100 2100 1200 2200 0111 0121 0211 0112 0212 0221 0122 0222 1101 2101 1201 1102 1202 2201 2102 2202 1011 2011 1021 2021 1012 2012 1022 2022 1110 2110 1120 2120 1210 2210 1220 2220 1111 2111 1121 2121 1211 1112 1212 2211 1221 2112 1122 2221 2122 2212 1222 2222 ---- ---- ---- ---- 3030 0303 0031 0013 0033 3001 1003 3003 0130 0310 0330 3100 1300 3300 0131 0313 0333 3101 1303 3303 3031 1013 3033 3130 1310 3330 3131 1313 3333 ---- ---- ---- ---- ---- ---- ---- 1000 0100 0010 0001 2000 0200 0020 0002 1020 0102 2010 0201 ";

pub fn knows(c: u32) -> bool {
    matches!(c, 0x2500..=0x259F | 0x2800..=0x28FF | 0xE0A0 | 0xE0A2 | 0xE0B0..=0xE0BF)
}
/// `pen`: the thickness of a thin line.
pub fn sign(c: u32, k: Cell, pen: f32) -> Option<Outline> {
    let mut o = Outline::default();
    match c {
        0x2500..=0x257F => lines(&mut o, c, k, pen)?,
        0x2580..=0x259F => blocks(&mut o, c, k),
        0x2800..=0x28FF => {
            let (r, h) = (k.w * 0.13, k.top - k.bottom);
            for bit in 0..8 {
                if c >> bit & 1 != 0 {
                    let (col, row) = if bit < 6 { (bit / 3, bit % 3) } else { (bit - 6, 3) };
                    dot(&mut o, k.w * (0.25 + 0.5 * col as f32), k.top - h * (0.125 + 0.25 * row as f32), r, r, false);
                }
            }
        }
        0xE0B0..=0xE0BF => prompt(&mut o, c, k, pen),
        0xE0A0 => {
            // A line that leaves another one
            let (w, m, u) = (k.w, (k.top + k.bottom) / 2.0, k.upem);
            let (x0, x1, y0, y1, r) = (w * 0.27, w * 0.73, m - u * 0.36, m + u * 0.36, w * 0.17);
            for (x, y) in [(x0, y1), (x0, y0), (x1, y1 - u * 0.14)] {
                dot(&mut o, x, y, r, r, false);
                dot(&mut o, x, y, r - pen * 0.85, r - pen * 0.85, true);
            }
            o.rect(x0 - pen / 2.0, y0 + r * 0.8, x0 + pen / 2.0, y1 - r * 0.8);
            let (a, b) = (y1 - u * 0.14 - r * 0.8, m - u * 0.12);
            o.polygon(&[(x1 - pen / 2.0, a), (x1 + pen / 2.0, a), (x1 + pen / 2.0, b + w * 0.05), (x0, b - w * 0.3), (x0, b - w * 0.3 + pen * 1.2), (x1 - pen / 2.0, b + w * 0.1)]);
            o = fix(o);
        }
        0xE0A2 => {
            let (w, m, u) = (k.w, (k.top + k.bottom) / 2.0, k.upem);
            o.rect(w * 0.12, m - u * 0.3, w * 0.88, m + u * 0.08);
            let (cx, cy, r) = (w * 0.5, m + u * 0.08, w * 0.26);
            half(&mut o, cx, cy, r, r * 1.1, pen);
        }
        _ => return None,
    }
    Some(o)
}
/// Every line of a sign goes clockwise.
fn fix(o: Outline) -> Outline {
    let mut out = Outline::default();
    for (i, l) in o.lines().enumerate() {
        let hole = i < 6 && i % 2 == 1;
        let mut v = l.to_vec();
        if (Outline::area(l) > 0.0) != hole {
            v.reverse();
        }
        out.p.extend(v);
        out.close();
    }
    out
}
fn quarter(o: &mut Outline, from: (f32, f32), to: (f32, f32), flat_first: bool) {
    let k = 0.5523;
    let (a, b) = if flat_first { ((from.0 + (to.0 - from.0) * k, from.1), (to.0, to.1 - (to.1 - from.1) * k)) } else { ((from.0, from.1 + (to.1 - from.1) * k), (to.0 - (to.0 - from.0) * k, to.1)) };
    cubic(o, from, a, b, to, 1.0);
}
pub fn dot(o: &mut Outline, x: f32, y: f32, rx: f32, ry: f32, hole: bool) {
    let mut p = Outline::default();
    p.p.push(Pt { x: x - rx, y, on: true });
    quarter(&mut p, (x - rx, y), (x, y + ry), false);
    quarter(&mut p, (x, y + ry), (x + rx, y), true);
    quarter(&mut p, (x + rx, y), (x, y - ry), false);
    quarter(&mut p, (x, y - ry), (x - rx, y), true);
    p.close();
    o.add(&if hole { p.turned() } else { p });
}
/// Half a ring that is open below.
fn half(o: &mut Outline, x: f32, y: f32, rx: f32, ry: f32, pen: f32) {
    o.p.push(Pt { x: x - rx, y, on: true });
    quarter(o, (x - rx, y), (x, y + ry), false);
    quarter(o, (x, y + ry), (x + rx, y), true);
    let (r, s) = (rx - pen, ry - pen);
    o.p.push(Pt { x: x + r, y, on: true });
    quarter(o, (x + r, y), (x, y + s), false);
    quarter(o, (x, y + s), (x - r, y), true);
    o.close();
}
fn lines(o: &mut Outline, c: u32, k: Cell, pen: f32) -> Option<()> {
    let (cx, cy) = (k.w / 2.0, (k.top + k.bottom) / 2.0);
    // A little over the edge, so that no thin gap shows between two cells
    let (ex, ey) = (k.w * 0.03, k.w * 0.03);
    let (l, r, b, t) = (-ex, k.w + ex, k.bottom - ey, k.top + ey);
    let i = (c - 0x2500) as usize;
    let row = &LINES[i * 5..i * 5 + 4];
    if row[0] != b'-' {
        let a = [row[0] - b'0', row[1] - b'0', row[2] - b'0', row[3] - b'0'];
        let g = pen * 1.1;
        let thick = |v: u8| match v { 1 => pen, 2 => pen * 2.0, _ => 0.0 };
        for d in 0..4 {
            let v = a[d];
            if v == 0 {
                continue;
            }
            // Seen along the arm from the middle to the edge: the arms on its two sides and the one behind it.
            let (left, right, behind) = (a[(d + 3) % 4], a[(d + 1) % 4], a[(d + 2) % 4]);
            let end = match d { 0 => cx - l, 1 => t - cy, 2 => r - cx, _ => cy - b };
            let mut arm = |from: f32, at: f32, pen: f32| {
                let (u0, u1, w0, w1) = (from, end, at - pen / 2.0, at + pen / 2.0);
                // `at` counts to the left of the arm: for the arm to the right that is up.
                match d {
                    0 => o.rect(cx - u1, cy - w1, cx - u0, cy - w0),
                    1 => o.rect(cx - w1, cy + u0, cx - w0, cy + u1),
                    2 => o.rect(cx + u0, cy + w0, cx + u1, cy + w1),
                    _ => o.rect(cx + w0, cy - u1, cx + w1, cy - u0),
                }
            };
            // Turning around the middle goes left, up, right, down, so the next arm is on the right side of this one.
            let (ls, rs) = (left, right);
            if v == 3 {
                for (at, near, far) in [(g, ls, rs), (-g, rs, ls)] {
                    let from = if near == 3 { g - pen / 2.0 } else if far == 3 { -g - pen / 2.0 } else { -thick(near.max(far)) / 2.0 };
                    arm(from, at, pen);
                }
            } else {
                let side = ls.max(rs);
                let from = if side == 3 { if ls == 3 && rs == 3 { if behind != 0 { 0.0 } else { g - pen / 2.0 } } else { -g - pen / 2.0 } } else { -thick(ls).max(thick(rs)) / 2.0 };
                arm(from, 0.0, thick(v));
            }
        }
        return Some(());
    }
    match c {
        0x2504..=0x250B | 0x254C..=0x254F => {
            let (n, code) = if c >= 0x254C { (2, c - 0x254C) } else if c >= 0x2508 { (4, c - 0x2508) } else { (3, c - 0x2504) };
            let p = if code & 1 != 0 { pen * 2.0 } else { pen } / 2.0;
            for i in 0..n {
                let (a, z) = ((i as f32 + 0.18) / n as f32, (i as f32 + 0.82) / n as f32);
                if code < 2 { o.rect(k.w * a, cy - p, k.w * z, cy + p) } else { let h = k.top - k.bottom; o.rect(cx - p, k.bottom + h * a, cx + p, k.bottom + h * z) }
            }
        }
        0x256D..=0x2570 => {
            let (right, down) = (matches!(c, 0x256D | 0x2570), c <= 0x256E);
            let rad = (k.w / 2.0).min((k.top - k.bottom) / 2.0);
            let (sx, sy) = (if right { 1.0 } else { -1.0 }, if down { -1.0 } else { 1.0 });
            let p = pen / 2.0;
            let mut q = Outline::default();
            let at = |x: f32, y: f32| (cx + sx * x, cy + sy * y);
            let far = if right { r - cx } else { cx - l };
            let low = if down { cy - b } else { t - cy };
            let put = |q: &mut Outline, x: f32, y: f32| { let (x, y) = at(x, y); q.p.push(Pt { x, y, on: true }) };
            put(&mut q, far, -p);
            put(&mut q, rad, -p);
            quarter(&mut q, at(rad, -p), at(-p, rad), true);
            put(&mut q, -p, low);
            put(&mut q, p, low);
            put(&mut q, p, rad);
            quarter(&mut q, at(p, rad), at(rad, p), false);
            put(&mut q, far, p);
            q.close();
            o.add(&q.clockwise());
        }
        0x2571..=0x2573 => {
            let (x, y) = (pen * 0.62, pen * 0.0);
            if c != 0x2572 { let mut q = Outline::default(); q.polygon(&[(-x, k.bottom - y), (k.w - x, k.top + y), (k.w + x, k.top + y), (x, k.bottom - y)]); o.add(&q.clockwise()); }
            if c != 0x2571 { let mut q = Outline::default(); q.polygon(&[(-x, k.top + y), (k.w - x, k.bottom - y), (k.w + x, k.bottom - y), (x, k.top + y)]); o.add(&q.clockwise()); }
        }
        _ => return None,
    }
    Some(())
}
fn blocks(o: &mut Outline, c: u32, k: Cell) {
    let h = k.top - k.bottom;
    let mut part = |x0: f32, y0: f32, x1: f32, y1: f32| o.rect(k.w * x0, k.bottom + h * y0, k.w * x1, k.bottom + h * y1);
    let e = |n: u32| n as f32 / 8.0;
    match c {
        0x2580 => part(0.0, 0.5, 1.0, 1.0),
        0x2581..=0x2588 => part(0.0, 0.0, 1.0, e(c - 0x2580)),
        0x2589..=0x258F => part(0.0, 0.0, e(0x2590 - c), 1.0),
        0x2590 => part(0.5, 0.0, 1.0, 1.0),
        0x2591..=0x2593 => {
            // Dots in a grid that goes on over the edges of the cell: 1/4, 1/2, 3/4 of the area
            let (nx, ny) = (4, 8);
            for y in 0..ny {
                for x in 0..nx {
                    let on = match c { 0x2591 => x % 2 == 0 && y % 2 == (x / 2) % 2, 0x2592 => (x + y) % 2 == 0, _ => !(x % 2 == 0 && y % 2 == (x / 2) % 2) };
                    if on { part(x as f32 / nx as f32, y as f32 / ny as f32, (x + 1) as f32 / nx as f32, (y + 1) as f32 / ny as f32); }
                }
            }
        }
        0x2594 => part(0.0, 7.0 / 8.0, 1.0, 1.0),
        0x2595 => part(7.0 / 8.0, 0.0, 1.0, 1.0),
        _ => {
            // Quarters: upper left 1, upper right 2, lower left 4, lower right 8
            let q = [4, 8, 1, 13, 9, 7, 11, 2, 6, 14][(c - 0x2596) as usize];
            for (bit, x, y) in [(1, 0.0, 0.5), (2, 0.5, 0.5), (4, 0.0, 0.0), (8, 0.5, 0.0)] {
                if q & bit != 0 { part(x, y, x + 0.5, y + 0.5); }
            }
        }
    }
}
/// The edges between the colours of a prompt. They reach a little over the flat edge and over the line, so that no gap shows.
fn prompt(o: &mut Outline, c: u32, k: Cell, pen: f32) {
    let (over, e) = (k.w * 0.04, k.w * 0.015);
    let (t, b, w) = (k.top + e, k.bottom - e, k.w);
    let m = (t + b) / 2.0;
    let mut q = Outline::default();
    let p = pen * 0.9;
    let flip = matches!(c, 0xE0B2 | 0xE0B3 | 0xE0B6 | 0xE0B7);
    match c {
        0xE0B0 | 0xE0B2 => q.polygon(&[(-over, t), (0.0, t), (w, m), (0.0, b), (-over, b)]),
        0xE0B1 | 0xE0B3 => q.polygon(&[(0.0, t), (p, t), (w, m), (p, b), (0.0, b), (w - p * 1.25, m)]),
        0xE0B4 | 0xE0B6 => {
            for (x, y) in [(-over, b), (-over, t), (0.0, t)] { q.p.push(Pt { x, y, on: true }); }
            quarter(&mut q, (0.0, t), (w, m), true);
            quarter(&mut q, (w, m), (0.0, b), false);
            q.close();
        }
        0xE0B5 | 0xE0B7 => {
            q.p.push(Pt { x: 0.0, y: t, on: true });
            quarter(&mut q, (0.0, t), (w, m), true);
            quarter(&mut q, (w, m), (0.0, b), false);
            q.p.push(Pt { x: 0.0, y: b + p, on: true });
            quarter(&mut q, (0.0, b + p), (w - p, m), true);
            quarter(&mut q, (w - p, m), (0.0, t - p), false);
            q.close();
        }
        0xE0B8 => q.polygon(&[(-over, t), (0.0, t), (w, b), (-over, b)]),
        0xE0BA => q.polygon(&[(w + over, t), (w, t), (0.0, b), (w + over, b)]),
        0xE0BC => q.polygon(&[(-over, b), (0.0, b), (w, t), (-over, t)]),
        0xE0BE => q.polygon(&[(w + over, b), (w, b), (0.0, t), (w + over, t)]),
        0xE0B9 | 0xE0BF => q.polygon(&[(-p * 0.6, t), (p * 0.6, t), (w + p * 0.6, b), (w - p * 0.6, b)]),
        _ => q.polygon(&[(-p * 0.6, b), (p * 0.6, b), (w + p * 0.6, t), (w - p * 0.6, t)]),
    }
    if flip {
        q.p.iter_mut().for_each(|p| p.x = w - p.x);
    }
    o.add(&q.clockwise());
}

/// The zero of a font with another inside: 'p' plain, 'd' dot, 's' slash. `None`: this zero cannot be taken apart cleanly.
pub fn zero(z: &Outline, how: char, pen: f32) -> Option<Outline> {
    let mut l: alloc::vec::Vec<(f32, Bounds, &[Pt])> = z.lines().map(|l| (Outline::area(l), Outline { ends: alloc::vec![l.len() as u16 - 1], p: l.to_vec() }.bounds().unwrap_or(Bounds { x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0 }), l)).collect();
    l.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    if l.len() < 2 {
        return None;
    }
    let o = l[0].1;
    // A slash that touches the ring cuts the hole into two pieces, one above and one below, about as large as each other (Fira Code).
    // Then the hole is made new: the outer line of the zero, as far in as the two pieces reach.
    let mut hole = l[1].2.to_vec();
    let mut i = l[1].1;
    if l.len() == 3 && l[1].0 * l[2].0 > 0.0 && l[2].0.abs() > l[1].0.abs() * 0.5 && l[1].1.h() < o.h() * 0.75 {
        i = i.with(l[2].1);
        hole = l[0].2.iter().rev().map(|p| Pt { x: i.x0 + (p.x - o.x0) * i.w() / o.w().max(1.0), y: i.y0 + (p.y - o.y0) * i.h() / o.h().max(1.0), on: p.on }).collect();
        l.truncate(2);
    }
    // The hole must be one piece in the middle, about as high as the sign itself; a slash that touches its edges cuts it into pieces.
    let inside = |a: Bounds, b: Bounds| a.x0 >= b.x0 && a.x1 <= b.x1 && a.y0 >= b.y0 && a.y1 <= b.y1;
    let middle = |a: f32, b: f32, c: f32, d: f32| ((a + b) - (c + d)).abs() < o.w() * 0.12;
    if l[0].0 * l[1].0 >= 0.0 || !inside(i, o) || i.h() < o.h() * 0.6 || !middle(i.x0, i.x1, o.x0, o.x1) || !middle(i.y0, i.y1, o.y0, o.y1) || l[2..].iter().any(|x| !inside(x.1, i)) {
        return None;
    }
    let mut out = Outline::default();
    for x in [l[0].2, &hole] {
        out.p.extend_from_slice(x);
        out.close();
    }
    let mut more = Outline::default();
    let (cx, cy) = ((i.x0 + i.x1) / 2.0, (i.y0 + i.y1) / 2.0);
    match how {
        'p' => {}
        'd' => { let r = (i.w() * 0.27).max(pen * 0.62).min(i.w() * 0.36); dot(&mut more, cx, cy, r, r * 1.25, false) }
        's' => {
            let (dx, dy, p) = (i.w() * 0.40, i.h() * 0.27, pen * 0.42);
            more.polygon(&[(cx - dx, cy - dy - p), (cx - dx, cy - dy + p), (cx + dx, cy + dy + p), (cx + dx, cy + dy - p)]);
        }
        _ => return None,
    }
    // In the same direction as the outer line of this font
    let more = more.clockwise();
    out.add(&if l[0].0 > 0.0 { more.turned() } else { more });
    Some(out)
}

/// The measures of the letters that a drawn joined sign follows, so that it fits its neighbours.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub w: f32,
    /// Thickness of "-", its middle, the middles of the two bars of "=", their distance from the edge.
    pub t: f32,
    pub axis: f32,
    pub low: f32,
    pub high: f32,
    pub side: f32,
    pub dot: f32,
    pub cap: f32,
    pub x: f32,
}
impl Ink {
    pub fn of(get: &dyn Fn(char) -> Option<Bounds>, w: f32, em: f32) -> Option<Ink> {
        let (h, e, d) = (get('-')?, get('=')?, get('.')?);
        let t = h.h().clamp(em * 0.015, em * 0.2);
        Some(Ink { w, t, axis: (h.y0 + h.y1) / 2.0, low: e.y0 + t / 2.0, high: e.y1 - t / 2.0, side: crate::num::between(e.x0, em * 0.03, w * 0.3), dot: (d.h() / 2.0).clamp(em * 0.02, em * 0.2), cap: get('H')?.y1, x: get('x')?.y1 })
    }
}
/// A line of straight pieces with sharp corners, `t` thick.
fn stroke(o: &mut Outline, p: &[(f32, f32)], t: f32) {
    let n = p.len();
    let way = |i: usize| { let (a, b) = (p[i], p[i + 1]); let l = crate::num::hypot(b.0 - a.0, b.1 - a.1).max(0.01); ((b.0 - a.0) / l, (b.1 - a.1) / l) };
    let side = |s: f32| -> alloc::vec::Vec<(f32, f32)> {
        (0..n).map(|i| {
            let (a, b) = (way(i.max(1) - 1), way(i.min(n - 2)));
            let k = (1.0 + a.0 * b.0 + a.1 * b.1).max(0.25);
            (p[i].0 - (a.1 + b.1) / k * s, p[i].1 + (a.0 + b.0) / k * s)
        }).collect()
    };
    let mut v = side(t / 2.0);
    let mut back = side(-t / 2.0);
    back.reverse();
    v.extend(back);
    let mut q = Outline::default();
    q.polygon(&v);
    o.add(&q.clockwise());
}
/// All rows that the engine can draw. Rows of arrows can have any length.
pub const DRAWN: [&str; 22] = ["=>", "->", "!=", "==", ">=", "<=", "|>", "<-", "!==", "===", "<=>", "::", ":=", "||", "-->", "<--", "<->", "==>", "<==", "<-->", "<==>", "<|"];
/// A joined sign over all its cells, from x = 0.
pub fn joined(s: &str, k: &Ink) -> Option<Outline> {
    if !DRAWN.contains(&s) {
        return None;
    }
    let mut o = Outline::default();
    let n = s.len() as f32;
    let (w, t, ax, m) = (n * k.w, k.t, k.axis, k.side);
    let (gap, mid, tip) = ((k.high - k.low) / 2.0, (k.high + k.low) / 2.0, w - m);
    let h = gap + t * 1.9;
    let bars = |o: &mut Outline, a: f32, b: f32| { o.rect(a, k.low - t / 2.0, b, k.low + t / 2.0); o.rect(a, k.high - t / 2.0, b, k.high + t / 2.0) };
    let three = |o: &mut Outline| { for y in [mid - gap * 1.7, mid, mid + gap * 1.7] { o.rect(m, y - t / 2.0, tip, y + t / 2.0) } };
    let head = |o: &mut Outline, right: bool, y: f32, h: f32| { let (a, b) = if right { (tip - h, tip) } else { (m + h, m) }; stroke(o, &[(a, y - h), (b, y), (a, y + h)], t) };
    let two = |o: &mut Outline, x: f32| { dot(o, x, k.dot, k.dot, k.dot, false); dot(o, x, k.x - k.dot, k.dot, k.dot, false) };
    let (l, r) = (s.starts_with('<'), s.ends_with('>'));
    match s {
        "==" => bars(&mut o, m, tip),
        "===" => three(&mut o),
        "!=" => { bars(&mut o, m, tip); stroke(&mut o, &[(w / 2.0 - h * 0.75, mid - h * 1.35), (w / 2.0 + h * 0.75, mid + h * 1.35)], t) }
        "!==" => { three(&mut o); stroke(&mut o, &[(w / 2.0 - h * 0.9, mid - h * 1.6), (w / 2.0 + h * 0.9, mid + h * 1.6)], t) }
        ">=" | "<=" => {
            let (a, b, low) = (k.w * 0.42, w - k.w * 0.42, mid - k.x * 0.62);
            let (a, b) = if s == ">=" { (a, b) } else { (b, a) };
            stroke(&mut o, &[(a, mid + k.x * 0.62), (b, mid + t * 0.6), (a, low + t * 1.7)], t);
            o.rect(a.min(b), low - t / 2.0, a.max(b), low + t / 2.0);
        }
        "|>" | "<|" => {
            let (a, b, y) = (k.w * 0.45, w - m * 1.6, k.x * 0.62);
            let (a, b) = if s == "|>" { (a, b) } else { (w - a, w - b) };
            stroke(&mut o, &[(a, ax - y), (b, ax), (a, ax + y)], t);
            o.rect(a - t / 2.0, ax - y - t * 0.7, a + t / 2.0, ax + y + t * 0.7);
        }
        "||" => for x in [w / 2.0 - k.w * 0.22, w / 2.0 + k.w * 0.22] { o.rect(x - t / 2.0, -k.cap * 0.2, x + t / 2.0, k.cap * 1.12) },
        "::" => { two(&mut o, w / 2.0 - k.w * 0.3); two(&mut o, w / 2.0 + k.w * 0.3) }
        ":=" => { bars(&mut o, k.w * 0.95, tip); for y in [k.high + k.dot * 0.3, k.low - k.dot * 0.3] { dot(&mut o, k.w * 0.55, y, k.dot, k.dot, false) } }
        _ if s.contains('=') => {
            let end = gap + t * 0.55;
            bars(&mut o, if l { m + end } else { m }, if r { tip - end } else { tip });
            if l { head(&mut o, false, mid, h) }
            if r { head(&mut o, true, mid, h) }
        }
        _ => {
            o.rect(if l { m + t * 0.7 } else { m }, ax - t / 2.0, if r { tip - t * 0.7 } else { tip }, ax + t / 2.0);
            if l { head(&mut o, false, ax, h * 0.9) }
            if r { head(&mut o, true, ax, h * 0.9) }
        }
    }
    Some(o)
}
