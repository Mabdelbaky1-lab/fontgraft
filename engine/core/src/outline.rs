//! The shape of one glyph: closed lines of straight pieces and simple (quadratic) curves, as TrueType keeps them.
use crate::num::{hypot, unit};
use crate::read::{Data, Put};
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
    pub on: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    /// The last point of each closed line.
    pub ends: Vec<u16>,
    pub p: Vec<Pt>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}
impl Bounds {
    pub fn with(self, o: Bounds) -> Bounds {
        Bounds { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }
    pub fn w(self) -> f32 {
        self.x1 - self.x0
    }
    pub fn h(self) -> f32 {
        self.y1 - self.y0
    }
}
/// Size and place: x' = sx*x + skew*y + dx, y' = sy*y + dy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub sx: f32,
    pub sy: f32,
    pub skew: f32,
    pub dx: f32,
    pub dy: f32,
}
impl Move {
    pub const NONE: Move = Move { sx: 1.0, sy: 1.0, skew: 0.0, dx: 0.0, dy: 0.0 };
    pub fn size(s: f32) -> Move {
        Move { sx: s, sy: s, ..Move::NONE }
    }
    pub fn go(self, x: f32, y: f32) -> (f32, f32) {
        (self.sx * x + self.skew * y + self.dx, self.sy * y + self.dy)
    }
}

impl Outline {
    pub fn is_empty(&self) -> bool {
        self.p.is_empty()
    }
    /// The corners of all points. For curves this can be a little larger than the ink; TrueType keeps the same box.
    pub fn bounds(&self) -> Option<Bounds> {
        let f = self.p.first()?;
        Some(self.p.iter().fold(Bounds { x0: f.x, y0: f.y, x1: f.x, y1: f.y }, |b, p| b.with(Bounds { x0: p.x, y0: p.y, x1: p.x, y1: p.y })))
    }
    /// Without single points, which some fonts leave behind: they show nothing but would count for the size.
    pub fn tidy(self) -> Outline {
        if self.lines().all(|l| l.len() > 1) {
            return self;
        }
        let mut o = Outline::default();
        for l in self.lines().filter(|l| l.len() > 1) {
            o.p.extend_from_slice(l);
            o.ends.push(o.p.len() as u16 - 1);
        }
        o
    }
    pub fn moved(&self, m: Move) -> Outline {
        Outline { ends: self.ends.clone(), p: self.p.iter().map(|q| { let (x, y) = m.go(q.x, q.y); Pt { x, y, on: q.on } }).collect() }
    }
    pub fn add(&mut self, o: &Outline) {
        if self.p.len() + o.p.len() > 60000 {
            return;
        }
        let base = self.p.len() as u16;
        self.ends.extend(o.ends.iter().map(|e| e + base));
        self.p.extend_from_slice(&o.p);
    }
    pub fn lines(&self) -> impl Iterator<Item = &[Pt]> + '_ {
        (0..self.ends.len()).map(move |i| {
            let a = if i == 0 { 0 } else { self.ends[i - 1] as usize + 1 };
            self.p.get(a..self.ends[i] as usize + 1).unwrap_or(&[])
        })
    }
    pub fn close(&mut self) {
        let from = self.ends.last().map_or(0, |e| *e as usize + 1);
        while self.p.len() > from + 1 && self.p[from].on && self.p.last().is_some_and(|l| l.on && l.x == self.p[from].x && l.y == self.p[from].y) {
            self.p.pop();
        }
        if self.p.len() > from + 1 {
            self.ends.push(self.p.len() as u16 - 1);
        } else {
            self.p.truncate(from);
        }
    }
    pub fn polygon(&mut self, points: &[(f32, f32)]) {
        self.p.extend(points.iter().map(|&(x, y)| Pt { x, y, on: true }));
        self.close();
    }
    /// A filled box, in the direction of TrueType's outer lines (clockwise).
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.polygon(&[(x0, y0), (x0, y1), (x1, y1), (x1, y0)]);
    }
    /// Twice the area, with a sign: below 0 for clockwise lines.
    pub fn area(line: &[Pt]) -> f32 {
        let mut a = 0.0;
        for (i, p) in line.iter().enumerate() {
            let q = &line[(i + 1) % line.len()];
            a += p.x * q.y - q.x * p.y;
        }
        a
    }
    pub fn turned(mut self) -> Outline {
        let mut a = 0;
        for e in &self.ends {
            self.p[a..=*e as usize].reverse();
            a = *e as usize + 1;
        }
        self
    }
    /// Are the outer lines counterclockwise? Then everything is turned, so that parts of different fonts can overlap.
    pub fn clockwise(self) -> Outline {
        let total: f32 = self.lines().map(Outline::area).sum();
        if total > 0.0 {
            self.turned()
        } else {
            self
        }
    }
    /// Thicker by `by` in all, half of it on each side. For a bold style that no designer has drawn.
    pub fn bolder(&self, by_x: f32, by_y: f32) -> Outline {
        let mut out = self.clone();
        let mut a = 0;
        for e in &self.ends {
            let line = &self.p[a..=*e as usize];
            let n = line.len();
            for i in 0..n {
                let p = line[i];
                let near = |step: usize| {
                    let mut k = i;
                    for _ in 0..n {
                        k = (k + step) % n;
                        let d = (line[k].x - p.x, line[k].y - p.y);
                        let l = hypot(d.0, d.1);
                        if l > 0.01 {
                            return (d.0 / l, d.1 / l);
                        }
                    }
                    (0.0, 0.0)
                };
                let (nx, ny) = near(1);
                let (px, py) = near(n - 1);
                // The way along the line before and after this point; outside is on the left of a clockwise line.
                let (ax, ay) = (nx, ny);
                let (bx, by) = (-px, -py);
                let d = (1.0 + ax * bx + ay * by).max(0.35);
                let (ox, oy) = (-(ay + by) / d, (ax + bx) / d);
                out.p[a + i].x = p.x + ox * by_x / 2.0;
                out.p[a + i].y = p.y + oy * by_y / 2.0;
            }
            a = *e as usize + 1;
        }
        out
    }
    /// Writes a simple glyph for the table `glyf` and gives back its left edge. Nothing at all for an empty one.
    /// Every line starts with a point on the curve, and lines without any inside are gone. CoreText shows nothing at all of a
    /// glyph that has a line of two points of which the first one is off the curve (seen with U+F0239 of a real icon font).
    pub fn neat(&self) -> Option<Outline> {
        if self.lines().all(|l| l.len() > 2 && l[0].on) {
            return None;
        }
        let mut o = Outline::default();
        for l in self.lines().filter(|l| l.len() > 2) {
            let k = l.iter().position(|q| q.on).unwrap_or(0);
            o.p.extend_from_slice(&l[k..]);
            o.p.extend_from_slice(&l[..k]);
            o.ends.push(o.p.len() as u16 - 1);
        }
        Some(o)
    }
    pub fn encode(&self, out: &mut Vec<u8>, overlaps: bool) -> i16 {
        if let Some(o) = self.neat() {
            if o.neat().is_none() { return o.encode(out, overlaps); }
        }
        if self.p.is_empty() || self.ends.is_empty() {
            return 0;
        }
        let q: Vec<(i16, i16, bool)> = self.p.iter().map(|p| (unit(p.x), unit(p.y), p.on)).collect();
        let (mut a, mut b, mut c, mut d) = (i16::MAX, i16::MAX, i16::MIN, i16::MIN);
        for p in &q {
            a = a.min(p.0);
            b = b.min(p.1);
            c = c.max(p.0);
            d = d.max(p.1);
        }
        for v in [self.ends.len() as i16, a, b, c, d] {
            out.pi(v);
        }
        for e in &self.ends {
            out.p16(*e);
        }
        out.p16(0);
        let put = |v: i16, short: u8, same: u8, b: &mut Vec<u8>| -> u8 {
            if v == 0 {
                same
            } else if v.unsigned_abs() < 256 {
                b.push(v.unsigned_abs() as u8);
                if v > 0 {
                    short | same
                } else {
                    short
                }
            } else {
                b.pi(v);
                0
            }
        };
        let (mut fl, mut xb, mut yb) = (Vec::with_capacity(q.len()), Vec::with_capacity(q.len() * 2), Vec::with_capacity(q.len() * 2));
        let (mut px, mut py) = (0i16, 0i16);
        for &(x, y, on) in &q {
            fl.push(put(x - px, 2, 16, &mut xb) | put(y - py, 4, 32, &mut yb) | on as u8);
            px = x;
            py = y;
        }
        if overlaps {
            fl[0] |= 0x40;
        }
        let mut i = 0;
        while i < fl.len() {
            let mut r = 0;
            while i + r + 1 < fl.len() && fl[i + r + 1] == fl[i] && r < 255 {
                r += 1;
            }
            if r > 0 {
                out.push(fl[i] | 8);
                out.push(r as u8);
            } else {
                out.push(fl[i]);
            }
            i += r + 1;
        }
        out.extend(xb);
        out.extend(yb);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        a
    }
    /// One simple glyph of `glyf`. `None`: damaged.
    pub fn decode(d: Data) -> Option<Outline> {
        Outline::decode_strict(d).map(|x| x.0)
    }
    /// The same, and whether every byte is as the format wants it. Browsers refuse a font for one wrong bit.
    pub fn decode_strict(d: Data) -> Option<(Outline, bool)> {
        let nc = d.i16(0);
        if nc <= 0 {
            return if nc == 0 { Some((Outline::default(), false)) } else { None };
        }
        let nc = nc as usize;
        if !d.has(10, nc * 2 + 2) {
            return None;
        }
        let ends: Vec<u16> = (0..nc).map(|i| d.u16(10 + i * 2)).collect();
        if ends.windows(2).any(|w| w[1] < w[0]) || ends[nc - 1] == u16::MAX {
            return None;
        }
        let np = ends[nc - 1] as usize + 1;
        let mut p = 12 + nc * 2 + d.u16(10 + nc * 2) as usize;
        let mut fl: Vec<u8> = Vec::with_capacity(np.min(d.len()));
        while fl.len() < np {
            if p >= d.len() {
                return None;
            }
            let f = d.u8(p);
            p += 1;
            fl.push(f);
            if f & 8 != 0 {
                for _ in 0..d.u8(p) {
                    fl.push(f);
                }
                p += 1;
            }
        }
        let clean = fl.len() == np && fl.iter().enumerate().all(|(i, f)| f & if i == 0 { 0x80 } else { 0xC0 } == 0);
        fl.truncate(np);
        let mut axis = |short: u8, same: u8| -> Vec<f32> {
            let mut v = 0i32;
            fl.iter()
                .map(|f| {
                    if f & short != 0 {
                        v += if f & same != 0 { d.u8(p) as i32 } else { -(d.u8(p) as i32) };
                        p += 1;
                    } else if f & same == 0 {
                        v += d.i16(p) as i32;
                        p += 2;
                    }
                    v as f32
                })
                .collect()
        };
        let (x, y) = (axis(2, 16), axis(4, 32));
        if p > d.len() {
            return None;
        }
        Some((Outline { ends, p: (0..np).map(|i| Pt { x: x[i], y: y[i], on: fl[i] & 1 != 0 }).collect() }, clean))
    }
    /// The same shape as a path for SVG, y downwards.
    pub fn svg(&self) -> alloc::string::String {
        use core::fmt::Write;
        let mut s = alloc::string::String::new();
        for l in self.lines() {
            self::walk(l, &mut |w| {
                let _ = match w {
                    Way::Start(x, y) => write!(s, "M{} {}", unit(x), -(unit(y) as i32)),
                    Way::Line(x, y) => write!(s, "L{} {}", unit(x), -(unit(y) as i32)),
                    Way::Curve(a, b, x, y) => write!(s, "Q{} {} {} {}", unit(a), -(unit(b) as i32), unit(x), -(unit(y) as i32)),
                };
            });
            s.push('Z');
        }
        s
    }
}
pub enum Way {
    Start(f32, f32),
    Line(f32, f32),
    Curve(f32, f32, f32, f32),
}
/// Goes along one closed line, with the points in between that TrueType leaves out.
pub fn walk(l: &[Pt], f: &mut dyn FnMut(Way)) {
    if l.is_empty() {
        return;
    }
    let mid = |a: Pt, b: Pt| Pt { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0, on: true };
    let n = l.len();
    let (start, first) = match l.iter().position(|p| p.on) {
        Some(i) => (l[i], i + 1),
        None => (mid(l[n - 1], l[0]), 0),
    };
    let count = if first == 0 { n } else { n - 1 };
    f(Way::Start(start.x, start.y));
    let mut hold: Option<Pt> = None;
    for k in 0..count {
        let p = l[(first + k) % n];
        match (hold, p.on) {
            (None, true) => f(Way::Line(p.x, p.y)),
            (None, false) => hold = Some(p),
            (Some(c), true) => {
                f(Way::Curve(c.x, c.y, p.x, p.y));
                hold = None;
            }
            (Some(c), false) => {
                let m = mid(c, p);
                f(Way::Curve(c.x, c.y, m.x, m.y));
                hold = Some(p);
            }
        }
    }
    if let Some(c) = hold {
        f(Way::Curve(c.x, c.y, start.x, start.y));
    }
}
