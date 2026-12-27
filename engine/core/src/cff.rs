//! Outlines of OTF fonts (CFF, version 1): cubic curves in small programs. They are turned into simple curves here.
use crate::num::sqrt;
use crate::outline::{Outline, Pt};
use crate::read::{fault, Data, Fault};
use alloc::vec::Vec;

/// A list of byte strings: where each one stands in the table.
#[derive(Clone, Default, Debug)]
struct Index(Vec<(usize, usize)>);
fn index(d: Data, at: usize) -> Option<(Index, usize)> {
    let n = d.u16(at) as usize;
    if !d.has(at, 2) {
        return None;
    }
    if n == 0 {
        return Some((Index::default(), at + 2));
    }
    let size = d.u8(at + 2) as usize;
    if !(1..=4).contains(&size) || !d.has(at + 3, (n + 1) * size) {
        return None;
    }
    let off = |i: usize| (0..size).fold(0usize, |v, k| v << 8 | d.u8(at + 3 + i * size + k) as usize);
    let base = at + 2 + (n + 1) * size;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (off(i), off(i + 1));
        if a < 1 || b < a || !d.has(base + a, b - a) {
            return None;
        }
        v.push((base + a, b - a));
    }
    Some((Index(v), base + off(n)))
}
/// The numbers of a "dictionary" that stand before each order.
fn dict(d: Data, mut f: impl FnMut(u16, &[f32])) {
    let mut s: Vec<f32> = Vec::new();
    let mut p = 0;
    while p < d.len() {
        let b = d.u8(p);
        p += 1;
        match b {
            0..=21 => {
                let op = if b == 12 { p += 1; 0x0C00 | d.u8(p - 1) as u16 } else { b as u16 };
                f(op, &s);
                s.clear();
            }
            28 => { s.push(d.i16(p) as f32); p += 2; }
            29 => { s.push(d.u32(p) as i32 as f32); p += 4; }
            30 => {
                let (mut v, mut scale, mut exp, mut neg, mut part) = (0f32, 0i32, 0i32, false, 0);
                let mut eneg = false;
                'all: while p < d.len() {
                    let c = d.u8(p);
                    p += 1;
                    for n in [c >> 4, c & 15] {
                        match n {
                            0..=9 if part == 2 => exp = (exp * 10 + n as i32).min(60),
                            0..=9 => { v = v * 10.0 + n as f32; if part == 1 { scale += 1 } }
                            10 => part = 1,
                            11 => part = 2,
                            12 => { part = 2; eneg = true }
                            14 => neg = true,
                            _ => break 'all,
                        }
                    }
                }
                let mut e = (if eneg { -exp } else { exp }) - scale;
                while e < 0 && e > -90 { v /= 10.0; e += 1; }
                while e > 0 { v *= 10.0; e -= 1; }
                s.push(if neg { -v } else { v });
            }
            32..=246 => s.push(b as f32 - 139.0),
            247..=250 => { s.push((b as f32 - 247.0) * 256.0 + d.u8(p) as f32 + 108.0); p += 1; }
            251..=254 => { s.push(-(b as f32 - 251.0) * 256.0 - d.u8(p) as f32 - 108.0); p += 1; }
            _ => {}
        }
        if s.len() > 513 {
            return;
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Cff {
    glyphs: Index,
    global: Index,
    /// The own subprograms of each part of the font; most fonts have one part.
    local: Vec<Index>,
    /// Which part a glyph belongs to.
    part: Vec<u8>,
    /// For signs that are made of two others: which glyph stands at which place of the standard list.
    names: Vec<u16>,
    pub scale: f32,
    /// What the owner says inside this table (the orders "Notice" and "Copyright"): place and length.
    said: Vec<(usize, usize)>,
}
impl Cff {
    pub fn open(d: Data) -> Result<Cff, Fault> {
        let bad = || Fault { code: "damaged", what: "CFF".into() };
        if d.u8(0) != 1 {
            return fault("unsupported", "CFF2");
        }
        let (_, at) = index(d, d.u8(2) as usize).ok_or_else(bad)?;
        let (tops, at) = index(d, at).ok_or_else(bad)?;
        let (texts, at) = index(d, at).ok_or_else(bad)?;
        let (global, _) = index(d, at).ok_or_else(bad)?;
        let top = tops.0.first().ok_or_else(bad)?;
        let (mut cs, mut private, mut fda, mut fds, mut charset) = (0, (0, 0), 0, 0, 0);
        let mut c = Cff { global, scale: 1.0, ..Cff::default() };
        let mut kind = 2;
        dict(d.part(top.0, top.1), |op, s| {
            let l = s.last().copied().unwrap_or(0.0).max(0.0) as usize;
            match op {
                // Texts are counted from 391: the ones before stand in no font, every program knows them.
                1 | 0x0C00 => c.said.extend(l.checked_sub(391).and_then(|i| texts.0.get(i))),
                15 => charset = l,
                17 => cs = l,
                18 if s.len() >= 2 => private = (s[0].max(0.0) as usize, l),
                0x0C06 => kind = l,
                0x0C07 if s.len() == 6 && s[0] > 0.0 => c.scale = s[0] * 1000.0,
                0x0C24 => fda = l,
                0x0C25 => fds = l,
                _ => {}
            }
        });
        if kind != 2 || cs == 0 {
            return fault("damaged", "CFF");
        }
        c.glyphs = index(d, cs).ok_or_else(bad)?.0;
        let n = c.glyphs.0.len();
        let subs = |(size, at): (usize, usize)| {
            let mut o = 0;
            dict(d.part(at, size), |op, s| if op == 19 { o = s.last().copied().unwrap_or(0.0).max(0.0) as usize });
            if o == 0 { Index::default() } else { index(d, at + o).map(|x| x.0).unwrap_or_default() }
        };
        if fda != 0 {
            for (a, l) in index(d, fda).ok_or_else(bad)?.0 .0 {
                let mut p = (0, 0);
                dict(d.part(a, l), |op, s| if op == 18 && s.len() >= 2 { p = (s[0].max(0.0) as usize, s[1].max(0.0) as usize) });
                c.local.push(subs(p));
            }
            c.part = alloc::vec![0; n];
            match d.u8(fds) {
                0 => (0..n).for_each(|i| c.part[i] = d.u8(fds + 1 + i)),
                3 => {
                    for k in 0..d.u16(fds + 1) as usize {
                        let r = fds + 3 + k * 3;
                        for g in d.u16(r) as usize..(d.u16(r + 3) as usize).min(n) {
                            c.part[g] = d.u8(r + 2);
                        }
                    }
                }
                _ => return fault("damaged", "CFF"),
            }
        } else {
            c.local.push(subs(private));
        }
        // The names are only needed for the old way to make an accented letter out of two.
        c.names = alloc::vec![0; n.max(1)];
        if charset <= 2 {
            (0..n).for_each(|g| c.names[g] = g as u16);
        } else {
            let (f, mut p, mut g) = (d.u8(charset), charset + 1, 1);
            while g < n && d.has(p, 2) {
                let first = d.u16(p);
                let more = match f { 0 => 0, 1 => d.u8(p + 2) as usize, _ => d.u16(p + 2) as usize };
                p += [2, 3, 4][f.min(2) as usize];
                for k in 0..=more {
                    if g < n {
                        c.names[g] = first.wrapping_add(k as u16);
                        g += 1;
                    }
                }
            }
        }
        Ok(c)
    }
    pub fn said(&self, d: Data) -> alloc::string::String {
        self.said.iter().map(|x| d.part(x.0, x.1).0.iter().map(|b| crate::font::mac(*b)).collect::<alloc::string::String>()).collect::<Vec<_>>().join("\n")
    }
    pub fn count(&self) -> usize {
        self.glyphs.0.len()
    }
    /// The shape of a glyph in simple curves that are at most `tol` units away from the drawn ones. `None`: damaged.
    pub fn outline(&self, d: Data, g: usize, tol: f32) -> Option<Outline> {
        let mut r = Run { cff: self, d, s: Vec::with_capacity(48), hints: 0, x: 0.0, y: 0.0, seen: false, open: false, out: Outline::default(), tol, steps: 0, local: self.local.get(*self.part.get(g).unwrap_or(&0) as usize)?, end: false };
        let &(a, l) = self.glyphs.0.get(g)?;
        r.run(d.part(a, l), 0)?;
        r.shut();
        // PostScript draws outer lines counterclockwise, TrueType clockwise.
        Some(r.out.turned())
    }
}
struct Run<'a> {
    cff: &'a Cff,
    d: Data<'a>,
    s: Vec<f32>,
    hints: usize,
    x: f32,
    y: f32,
    seen: bool,
    open: bool,
    out: Outline,
    tol: f32,
    steps: usize,
    local: &'a Index,
    end: bool,
}
impl Run<'_> {
    fn shut(&mut self) {
        if self.open {
            self.out.close();
            self.open = false;
        }
    }
    fn start(&mut self, dx: f32, dy: f32) {
        self.shut();
        self.x += dx;
        self.y += dy;
        self.out.p.push(Pt { x: self.x, y: self.y, on: true });
        self.open = true;
    }
    fn line(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
        self.out.p.push(Pt { x: self.x, y: self.y, on: true });
    }
    fn curve(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        let p0 = (self.x, self.y);
        let p1 = (p0.0 + a, p0.1 + b);
        let p2 = (p1.0 + c, p1.1 + d);
        let p3 = (p2.0 + e, p2.1 + f);
        cubic(&mut self.out, p0, p1, p2, p3, self.tol);
        self.x = p3.0;
        self.y = p3.1;
    }
    /// The first order of a program may have the width in front.
    fn width(&mut self, odd: bool) {
        if !self.seen {
            self.seen = true;
            if odd && !self.s.is_empty() {
                self.s.remove(0);
            }
        }
    }
    fn run(&mut self, c: Data, depth: u8) -> Option<()> {
        if depth > 10 {
            return None;
        }
        let mut p = 0;
        while p < c.len() && !self.end {
            self.steps += 1;
            if self.steps > 200_000 || self.s.len() > 192 || self.out.p.len() > 50_000 {
                return None;
            }
            let b = c.u8(p);
            p += 1;
            match b {
                28 => { self.s.push(c.i16(p) as f32); p += 2; continue; }
                32..=246 => { self.s.push(b as f32 - 139.0); continue; }
                247..=250 => { self.s.push((b as f32 - 247.0) * 256.0 + c.u8(p) as f32 + 108.0); p += 1; continue; }
                251..=254 => { self.s.push(-(b as f32 - 251.0) * 256.0 - c.u8(p) as f32 - 108.0); p += 1; continue; }
                255 => { self.s.push(c.u32(p) as i32 as f32 / 65536.0); p += 4; continue; }
                10 | 29 => {
                    let list = if b == 10 { self.local } else { &self.cff.global };
                    let n = list.0.len();
                    let bias = if n < 1240 { 107 } else if n < 33900 { 1131 } else { 32768 };
                    let i = self.s.pop()? as i32 + bias;
                    let &(a, l) = list.0.get(usize::try_from(i).ok()?)?;
                    self.run(self.d.part(a, l), depth + 1)?;
                    continue;
                }
                11 => return Some(()),
                1 | 3 | 18 | 23 => { self.width(self.s.len() % 2 == 1); self.hints += self.s.len() / 2; }
                19 | 20 => { self.width(self.s.len() % 2 == 1); self.hints += self.s.len() / 2; p += self.hints.div_ceil(8); }
                21 => { self.width(self.s.len() > 2); let n = self.s.len(); if n < 2 { return None; } self.start(self.s[n - 2], self.s[n - 1]); }
                22 => { self.width(self.s.len() > 1); let v = *self.s.last()?; self.start(v, 0.0); }
                4 => { self.width(self.s.len() > 1); let v = *self.s.last()?; self.start(0.0, v); }
                14 => {
                    self.width(self.s.len() == 1 || self.s.len() == 5);
                    if self.s.len() >= 4 {
                        let (x, y, base, accent) = (self.s[0], self.s[1], self.s[2], self.s[3]);
                        self.shut();
                        for (code, dx, dy) in [(base, 0.0, 0.0), (accent, x, y)] {
                            let name = standard(code as u8);
                            let g = self.cff.names.iter().position(|n| *n == name)?;
                            if depth > 0 {
                                return None;
                            }
                            let &(a, l) = self.cff.glyphs.0.get(g)?;
                            self.s.clear();
                            (self.x, self.y, self.hints, self.seen, self.end) = (dx, dy, 0, false, false);
                            self.run(self.d.part(a, l), 9)?;
                            self.shut();
                        }
                    }
                    self.end = true;
                }
                _ => {
                    let s = core::mem::take(&mut self.s);
                    let v = |i: usize| s.get(i).copied().unwrap_or(0.0);
                    let n = s.len();
                    if b != 12 && !self.open {
                        return None;
                    }
                    match b {
                        5 => (0..n / 2).for_each(|i| self.line(v(i * 2), v(i * 2 + 1))),
                        6 | 7 => (0..n).for_each(|i| if (i % 2 == 0) == (b == 6) { self.line(v(i), 0.0) } else { self.line(0.0, v(i)) }),
                        8 => (0..n / 6).for_each(|k| { let i = k * 6; self.curve(v(i), v(i + 1), v(i + 2), v(i + 3), v(i + 4), v(i + 5)) }),
                        24 => {
                            let k = n.saturating_sub(2) / 6;
                            (0..k).for_each(|k| { let i = k * 6; self.curve(v(i), v(i + 1), v(i + 2), v(i + 3), v(i + 4), v(i + 5)) });
                            self.line(v(k * 6), v(k * 6 + 1));
                        }
                        25 => {
                            let k = n.saturating_sub(6) / 2;
                            (0..k).for_each(|i| self.line(v(i * 2), v(i * 2 + 1)));
                            let i = k * 2;
                            self.curve(v(i), v(i + 1), v(i + 2), v(i + 3), v(i + 4), v(i + 5));
                        }
                        26 | 27 => {
                            let mut i = n % 4 % 2;
                            let mut first = if i == 1 { v(0) } else { 0.0 };
                            while i + 4 <= n {
                                if b == 26 { self.curve(first, v(i), v(i + 1), v(i + 2), 0.0, v(i + 3)) } else { self.curve(v(i), first, v(i + 1), v(i + 2), v(i + 3), 0.0) }
                                first = 0.0;
                                i += 4;
                            }
                        }
                        30 | 31 => {
                            let (mut i, mut flat) = (0, b == 31);
                            while i + 4 <= n {
                                let last = if n - i == 5 { v(i + 4) } else { 0.0 };
                                if flat { self.curve(v(i), 0.0, v(i + 1), v(i + 2), last, v(i + 3)) } else { self.curve(0.0, v(i), v(i + 1), v(i + 2), v(i + 3), last) }
                                flat = !flat;
                                i += 4;
                            }
                        }
                        12 => {
                            let e = c.u8(p);
                            p += 1;
                            if (34..=37).contains(&e) && !self.open {
                                return None;
                            }
                            match e {
                                34 => { self.curve(v(0), 0.0, v(1), v(2), v(3), 0.0); self.curve(v(4), 0.0, v(5), -v(2), v(6), 0.0) }
                                35 => { self.curve(v(0), v(1), v(2), v(3), v(4), v(5)); self.curve(v(6), v(7), v(8), v(9), v(10), v(11)) }
                                36 => { self.curve(v(0), v(1), v(2), v(3), v(4), 0.0); self.curve(v(5), 0.0, v(6), v(7), v(8), -(v(1) + v(3) + v(7))) }
                                37 => {
                                    let (dx, dy) = (v(0) + v(2) + v(4) + v(6) + v(8), v(1) + v(3) + v(5) + v(7) + v(9));
                                    self.curve(v(0), v(1), v(2), v(3), v(4), v(5));
                                    let wide = dx.abs() > dy.abs();
                                    let (x, y) = if wide { (v(10), -dy) } else { (-dx, v(10)) };
                                    self.curve(v(6), v(7), v(8), v(9), x, y)
                                }
                                // Arithmetic: only few old fonts use it. The numbers stay on the pile.
                                9 | 10 | 11 | 12 | 14 | 18 | 24 | 26 | 27 | 28 => {
                                    self.s = s;
                                    let a = self.s.pop()?;
                                    match e {
                                        9 => self.s.push(a.abs()),
                                        14 => self.s.push(-a),
                                        26 => self.s.push(sqrt(a)),
                                        18 => {}
                                        27 => self.s.extend([a, a]),
                                        _ => {
                                            let b = self.s.pop()?;
                                            match e {
                                                10 => self.s.push(b + a),
                                                11 => self.s.push(b - a),
                                                12 => self.s.push(if a == 0.0 { 0.0 } else { b / a }),
                                                24 => self.s.push(b * a),
                                                _ => self.s.extend([a, b]),
                                            }
                                        }
                                    }
                                    continue;
                                }
                                _ => return None,
                            }
                        }
                        _ => return None,
                    }
                }
            }
            self.s.clear();
        }
        Some(())
    }
}
/// One cubic curve as a few simple ones.
pub fn cubic(o: &mut Outline, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), tol: f32) {
    let (ex, ey) = (p3.0 - 3.0 * p2.0 + 3.0 * p1.0 - p0.0, p3.1 - 3.0 * p2.1 + 3.0 * p1.1 - p0.1);
    let err = 0.0481 * sqrt(ex * ex + ey * ey);
    let mut n = 1;
    while n < 12 && err > tol * (n * n * n) as f32 {
        n += 1;
    }
    let at = |t: f32| {
        let u = 1.0 - t;
        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        (a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0, a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1)
    };
    let slope = |t: f32| {
        let u = 1.0 - t;
        let (a, b, c) = (3.0 * u * u, 6.0 * u * t, 3.0 * t * t);
        (a * (p1.0 - p0.0) + b * (p2.0 - p1.0) + c * (p3.0 - p2.0), a * (p1.1 - p0.1) + b * (p2.1 - p1.1) + c * (p3.1 - p2.1))
    };
    let h = 1.0 / n as f32;
    for i in 0..n {
        let (t0, t1) = (i as f32 * h, (i + 1) as f32 * h);
        let (a, b) = (at(t0), if i + 1 == n { p3 } else { at(t1) });
        let (da, db) = (slope(t0), slope(t1));
        let c = ((a.0 + b.0) / 2.0 + (da.0 - db.0) * h / 4.0, (a.1 + b.1) / 2.0 + (da.1 - db.1) * h / 4.0);
        o.p.push(Pt { x: c.0, y: c.1, on: false });
        o.p.push(Pt { x: b.0, y: b.1, on: true });
    }
}
/// Adobe's standard list: which name stands at a code. Only the letters and accents that such signs use.
fn standard(c: u8) -> u16 {
    match c {
        32..=126 => c as u16 - 31,
        161..=175 => c as u16 - 65,
        177..=180 => c as u16 - 66,
        182..=189 => c as u16 - 67,
        191 => 123,
        193..=200 => c as u16 - 69,
        202..=203 => c as u16 - 70,
        205..=208 => c as u16 - 71,
        225 => 138, 227 => 139, 232 => 140, 233 => 141, 234 => 142, 235 => 143, 241 => 144, 245 => 145, 248 => 146, 249 => 147, 250 => 148, 251 => 149,
        _ => 0,
    }
}
