//! Variable fonts: one file with many weights. Takes one place on its axes (a named style, or a weight) and gives the points of that place.
use crate::outline::Pt;
use crate::read::{Data, Tag};
use alloc::{string::String, vec, vec::Vec};

#[derive(Clone, Debug)]
pub struct Axis {
    pub tag: Tag,
    pub min: f32,
    pub def: f32,
    pub max: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Var {
    pub axes: Vec<Axis>,
    /// The number of its name, and its place on the axes.
    pub named: Vec<(u16, Vec<f32>)>,
    pub label: String,
    /// The chosen place, from -1 to 1 on each axis. All 0: the drawn default.
    pub at: Vec<f32>,
    /// The chosen place in the units of the axes.
    pub user: Vec<f32>,
}
fn fixed(d: Data, o: usize) -> f32 {
    d.u32(o) as i32 as f32 / 65536.0
}
impl Var {
    pub fn open(d: Data) -> Option<Var> {
        let (at, n, size, m, isize) = (d.u16(4) as usize, d.u16(8) as usize, d.u16(10) as usize, d.u16(12) as usize, d.u16(14) as usize);
        if n == 0 || n > 64 || size < 20 || isize < 4 + n * 4 || !d.has(at, n * size) {
            return None;
        }
        let axes: Vec<Axis> = (0..n).map(|i| { let o = at + i * size; Axis { tag: d.tag(o), min: fixed(d, o + 4), def: fixed(d, o + 8), max: fixed(d, o + 12) } }).collect();
        if axes.iter().any(|a| !(a.min <= a.def && a.def <= a.max)) {
            return None;
        }
        let from = at + n * size;
        let named = (0..m).filter(|i| d.has(from + i * isize, isize)).map(|i| { let o = from + i * isize; (d.u16(o), (0..n).map(|k| fixed(d, o + 4 + k * 4)).collect()) }).collect();
        let user = axes.iter().map(|a| a.def).collect();
        Some(Var { at: vec![0.0; n], axes, named, user, label: String::new() })
    }
    pub fn is_default(&self) -> bool {
        self.at.iter().all(|v| *v == 0.0)
    }
    pub fn place(&mut self, user: &[f32], avar: Data) {
        let mut p = 8;
        for (i, a) in self.axes.iter().enumerate() {
            let u = crate::num::between(user.get(i).copied().unwrap_or(a.def), a.min, a.max);
            self.user[i] = u;
            let mut v = if u < a.def { -(a.def - u) / (a.def - a.min) } else if u > a.def { (u - a.def) / (a.max - a.def) } else { 0.0 };
            if avar.u16(0) == 1 && i < avar.u16(6) as usize {
                let n = avar.u16(p) as usize;
                let (mut last, mut out) = ((-1.0f32, -1.0f32), None);
                for k in 0..n {
                    let q = (avar.f2(p + 2 + k * 4), avar.f2(p + 4 + k * 4));
                    if v <= q.0 {
                        out = Some(if k == 0 || q.0 <= last.0 { q.1 } else { last.1 + (v - last.0) / (q.0 - last.0) * (q.1 - last.1) });
                        break;
                    }
                    last = q;
                }
                if n > 0 {
                    v = out.unwrap_or(last.1);
                }
                p += 2 + n * 4;
            }
            self.at[i] = crate::num::round(v * 16384.0) / 16384.0;
        }
    }
    /// How far each point of a glyph moves. The four last points stand for the edges of the glyph.
    pub fn deltas(&self, gvar: Data, g: usize, pts: &[Pt], ends: &[u16]) -> Option<Vec<(f32, f32)>> {
        let (n, np) = (self.axes.len(), pts.len());
        let mut all = vec![(0f32, 0f32); np];
        if gvar.is_empty() || g >= gvar.u16(12) as usize {
            return Some(all);
        }
        if gvar.u16(4) as usize != n {
            return None;
        }
        let (shared, tuples, base) = (gvar.u16(6) as usize, gvar.u32(8) as usize, gvar.u32(16) as usize);
        let off = |i: usize| if gvar.u16(14) & 1 != 0 { gvar.u32(20 + i * 4) as usize } else { gvar.u16(20 + i * 2) as usize * 2 };
        let (a, b) = (off(g), off(g + 1));
        if b <= a {
            return Some(all);
        }
        let d = gvar.part(base.checked_add(a)?, b - a);
        if d.is_empty() {
            return None;
        }
        let count = d.u16(0);
        let mut data = d.u16(2) as usize;
        let mut common = None;
        if count & 0x8000 != 0 {
            common = points(d, &mut data, np)?;
        }
        let mut h = 4;
        for _ in 0..count & 0xFFF {
            if !d.has(h, 4) {
                return None;
            }
            let (size, idx) = (d.u16(h) as usize, d.u16(h + 2));
            h += 4;
            let peak = if idx & 0x8000 != 0 { h += n * 2; d.at(h - n * 2) } else { let i = (idx & 0xFFF) as usize; if i >= shared { return None; } gvar.at(tuples + i * n * 2) };
            let between = if idx & 0x4000 != 0 { h += n * 4; Some(d.at(h - n * 4)) } else { None };
            let mut s = 1.0f32;
            for (i, &v) in self.at.iter().enumerate() {
                let p = peak.f2(i * 2);
                s *= weight(v, p, between.map(|b| (b.f2(i * 2), b.f2((n + i) * 2))));
            }
            let mut p = data;
            data += size;
            if s == 0.0 {
                continue;
            }
            let own = if idx & 0x2000 != 0 { points(d, &mut p, np)? } else { common.clone() };
            let m = own.as_ref().map_or(np, |v| v.len());
            let xs = numbers(d, &mut p, m)?;
            let ys = numbers(d, &mut p, m)?;
            match own {
                None => (0..np).for_each(|i| { all[i].0 += xs[i] * s; all[i].1 += ys[i] * s }),
                Some(list) => {
                    let mut t: Vec<Option<(f32, f32)>> = vec![None; np];
                    for (k, &i) in list.iter().enumerate() {
                        if let Some(q) = t.get_mut(i as usize) {
                            *q = Some((xs[k], ys[k]));
                        }
                    }
                    between_points(&mut t, pts, ends);
                    for (o, v) in all.iter_mut().zip(&t) {
                        if let Some(v) = v {
                            o.0 += v.0 * s;
                            o.1 += v.1 * s;
                        }
                    }
                }
            }
        }
        Some(all)
    }
    /// A number in the layout tables that changes with the weight.
    pub fn store(&self, d: Data, outer: usize, inner: usize) -> f32 {
        if d.is_empty() || outer >= d.u16(6) as usize {
            return 0.0;
        }
        let (regions, data) = (d.at(d.u32(2) as usize), d.at(d.u32(8 + outer * 4) as usize));
        let (count, words, n) = (data.u16(0) as usize, data.u16(2), data.u16(4) as usize);
        if inner >= count || regions.u16(0) as usize != self.axes.len() {
            return 0.0;
        }
        let (long, words) = (words & 0x8000 != 0, (words & 0x7FFF) as usize);
        let (big, small) = if long { (4, 2) } else { (2, 1) };
        let row = 6 + n * 2 + inner * (words.min(n) * big + n.saturating_sub(words) * small);
        let (mut at, mut sum) = (row, 0.0);
        for k in 0..n {
            let size = if k < words { big } else { small };
            let v = match size { 4 => data.u32(at) as i32 as f32, 2 => data.i16(at) as f32, _ => data.u8(at) as i8 as f32 };
            at += size;
            let r = 4 + data.u16(6 + k * 2) as usize * self.axes.len() * 6;
            let s: f32 = self.at.iter().enumerate().map(|(i, &v)| { let o = r + i * 6; weight(v, regions.f2(o + 2), Some((regions.f2(o), regions.f2(o + 4)))) }).product();
            sum += v * s;
        }
        sum
    }
}
fn weight(v: f32, p: f32, between: Option<(f32, f32)>) -> f32 {
    if p == 0.0 || v == p {
        return 1.0;
    }
    match between {
        Some((a, e)) if a <= p && p <= e && !(a < 0.0 && e > 0.0) => {
            if v <= a || v >= e { 0.0 } else if v < p { (v - a) / (p - a) } else { (e - v) / (e - p) }
        }
        Some(_) => 1.0,
        None => if v == 0.0 || v < p.min(0.0) || v > p.max(0.0) { 0.0 } else { v / p },
    }
}
/// Which points a change is for. `Some(None)`: all of them.
#[allow(clippy::type_complexity)]
fn points(d: Data, p: &mut usize, np: usize) -> Option<Option<Vec<u16>>> {
    let mut n = d.u8(*p) as usize;
    *p += 1;
    if n == 0 {
        return Some(None);
    }
    if n & 0x80 != 0 {
        n = (n & 0x7F) << 8 | d.u8(*p) as usize;
        *p += 1;
    }
    if n > np + 4 {
        return None;
    }
    let (mut v, mut last) = (Vec::with_capacity(n), 0u16);
    while v.len() < n {
        if *p >= d.len() {
            return None;
        }
        let c = d.u8(*p);
        *p += 1;
        for _ in 0..=c & 0x7F {
            if v.len() >= n {
                break;
            }
            let step = if c & 0x80 != 0 { *p += 2; d.u16(*p - 2) } else { *p += 1; d.u8(*p - 1) as u16 };
            last = last.wrapping_add(step);
            v.push(last);
        }
    }
    Some(Some(v))
}
fn numbers(d: Data, p: &mut usize, n: usize) -> Option<Vec<f32>> {
    let mut v = Vec::with_capacity(n);
    while v.len() < n {
        if *p >= d.len() {
            return None;
        }
        let c = d.u8(*p);
        *p += 1;
        for _ in 0..=c & 0x3F {
            if v.len() >= n {
                break;
            }
            v.push(match c & 0xC0 {
                0x80 => 0.0,
                0x40 => { *p += 2; d.i16(*p - 2) as f32 }
                0 => { *p += 1; d.u8(*p - 1) as i8 as f32 }
                _ => { *p += 4; d.u32(*p - 4) as i32 as f32 }
            });
        }
    }
    Some(v)
}
/// Points without a number of their own follow their neighbours on the line.
fn between_points(t: &mut [Option<(f32, f32)>], pts: &[Pt], ends: &[u16]) {
    let mut a = 0;
    for &e in ends {
        let e = e as usize;
        if e >= t.len() || e < a {
            return;
        }
        let known: Vec<usize> = (a..=e).filter(|i| t[*i].is_some()).collect();
        if !known.is_empty() {
            for (k, &i) in known.iter().enumerate() {
                let j = known[(k + 1) % known.len()];
                let (di, dj) = (t[i].unwrap_or_default(), t[j].unwrap_or_default());
                let mut m = if i == e { a } else { i + 1 };
                while m != j {
                    let one = |p: f32, x: f32, y: f32, dx: f32, dy: f32| {
                        let (x, y, dx, dy) = if x <= y { (x, y, dx, dy) } else { (y, x, dy, dx) };
                        if x == y { if dx == dy { dx } else { 0.0 } } else if p <= x { dx } else if p >= y { dy } else { dx + (p - x) / (y - x) * (dy - dx) }
                    };
                    t[m] = Some((one(pts[m].x, pts[i].x, pts[j].x, di.0, dj.0), one(pts[m].y, pts[i].y, pts[j].y, di.1, dj.1)));
                    m = if m == e { a } else { m + 1 };
                }
            }
        }
        a = e + 1;
    }
}
