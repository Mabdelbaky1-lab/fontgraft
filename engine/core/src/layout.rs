//! The rules of a font: which glyphs are swapped (GSUB), where marks sit (GPOS), and what kind of glyph each one is (GDEF).
//! Reading is strict: one wrong place, and the whole table counts as damaged. Writing covers the kinds that a mix needs.
use crate::font::Font;
use crate::read::{Data, Put, Tag};
use alloc::{collections::BTreeMap, vec, vec::Vec};

pub type Place = (f32, f32);
type Rows<T> = Vec<(u16, T)>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Classes(pub Rows<u16>);
impl Classes {
    pub fn of(&self, g: u16) -> u16 {
        self.0.binary_search_by_key(&g, |x| x.0).map_or(0, |i| self.0[i].1)
    }
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Rule {
    /// Counted from the first glyph backwards.
    pub back: Vec<u16>,
    /// Without the first glyph.
    pub input: Vec<u16>,
    pub ahead: Vec<u16>,
    /// Which lookup works at which place of the input.
    pub acts: Vec<(u16, u16)>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Sub {
    Single(Rows<u16>),
    Multiple(Rows<Vec<u16>>),
    Alternate(Rows<Vec<u16>>),
    Ligature(Rows<Vec<(Vec<u16>, u16)>>),
    Rules(Rows<Vec<Rule>>),
    Classed { cover: Vec<u16>, back: Classes, input: Classes, ahead: Classes, sets: Vec<Vec<Rule>> },
    Covers { back: Vec<Vec<u16>>, input: Vec<Vec<u16>>, ahead: Vec<Vec<u16>>, acts: Vec<(u16, u16)> },
    Reverse { back: Vec<Vec<u16>>, ahead: Vec<Vec<u16>>, map: Rows<u16> },
    /// Moves: x, y and the width.
    Shift(Rows<[f32; 3]>),
    Joints(Rows<(Option<Place>, Option<Place>)>),
    /// Marks with their class and own point; for each base its points by class. For ligatures one row for each part.
    Marks { marks: Rows<(u16, Place)>, bases: Rows<Vec<Vec<Option<Place>>>>, to_mark: bool },
    /// Pairs and the like: nothing that a coding font needs.
    Other,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Lookup {
    pub kind: u16,
    pub flag: u16,
    pub filter: Option<u16>,
    pub subs: Vec<Sub>,
    /// Where the parts stand in the table, to use them unchanged.
    pub at: Vec<u32>,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Script {
    pub tag: Tag,
    /// The first one is the default (tag 0). Each: a feature that is always on, and the others.
    pub langs: Vec<(Tag, Option<u16>, Vec<u16>)>,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Layout {
    pub lookups: Vec<Lookup>,
    pub features: Vec<(Tag, Vec<u16>)>,
    pub scripts: Vec<Script>,
}

struct Reader<'a> {
    d: Data<'a>,
    n: usize,
    left: usize,
    font: Option<&'a Font>,
    store: Data<'a>,
}
impl<'a> Reader<'a> {
    fn list(&mut self, n: usize, at: usize, size: usize) -> Option<usize> {
        self.left = self.left.checked_sub(n + 1)?;
        self.d.has(at, n * size).then_some(n)
    }
    fn words(&mut self, at: usize, n: usize) -> Option<Vec<u16>> {
        self.list(n, at, 2)?;
        Some((0..n).map(|i| self.d.u16(at + i * 2)).collect())
    }
    fn glyphs(&mut self, at: usize, n: usize) -> Option<Vec<u16>> {
        self.words(at, n).filter(|v| v.iter().all(|g| (*g as usize) < self.n))
    }
    /// The glyphs of a coverage table, in their order.
    fn cover(&mut self, at: usize) -> Option<Vec<u16>> {
        let n = self.d.u16(at + 2) as usize;
        let v = match self.d.u16(at) {
            1 => self.glyphs(at + 4, n)?,
            2 => {
                self.list(n, at + 4, 6)?;
                let mut v = Vec::new();
                for i in 0..n {
                    let r = at + 4 + i * 6;
                    let (a, b) = (self.d.u16(r), self.d.u16(r + 2));
                    if a > b || b as usize >= self.n || self.d.u16(r + 4) as usize != v.len() {
                        return None;
                    }
                    self.left = self.left.checked_sub((b - a) as usize)?;
                    v.extend(a..=b);
                }
                v
            }
            _ => return None,
        };
        v.windows(2).all(|w| w[0] < w[1]).then_some(v)
    }
    fn covers(&mut self, base: usize, at: usize, n: usize) -> Option<Vec<Vec<u16>>> {
        self.list(n, at, 2)?;
        (0..n).map(|i| self.cover(base + self.d.u16(at + i * 2) as usize)).collect()
    }
    fn classes(&mut self, at: usize) -> Option<Classes> {
        let mut v = Vec::new();
        match self.d.u16(at) {
            1 => {
                let (first, n) = (self.d.u16(at + 2) as usize, self.d.u16(at + 4) as usize);
                self.list(n, at + 6, 2)?;
                for i in 0..n {
                    let c = self.d.u16(at + 6 + i * 2);
                    if c != 0 && first + i < self.n {
                        v.push(((first + i) as u16, c));
                    }
                }
            }
            2 => {
                let n = self.d.u16(at + 2) as usize;
                self.list(n, at + 4, 6)?;
                for i in 0..n {
                    let r = at + 4 + i * 6;
                    let (a, b, c) = (self.d.u16(r), self.d.u16(r + 2), self.d.u16(r + 4));
                    if a > b || b as usize >= self.n || v.last().is_some_and(|l: &(u16, u16)| l.0 >= a) {
                        return None;
                    }
                    self.left = self.left.checked_sub((b - a) as usize)?;
                    if c != 0 {
                        v.extend((a..=b).map(|g| (g, c)));
                    }
                }
            }
            _ => return None,
        }
        Some(Classes(v))
    }
    fn acts(&mut self, at: usize, n: usize, input: usize) -> Option<Vec<(u16, u16)>> {
        self.list(n, at, 4)?;
        let v: Vec<(u16, u16)> = (0..n).map(|i| (self.d.u16(at + i * 4), self.d.u16(at + i * 4 + 2))).collect();
        v.iter().all(|a| (a.0 as usize) < input).then_some(v)
    }
    fn rules(&mut self, at: usize, chain: bool, glyphs: bool) -> Option<Vec<Rule>> {
        let n = self.d.u16(at) as usize;
        self.list(n, at + 2, 2)?;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let mut p = at + self.d.u16(at + 2 + i * 2) as usize;
            let mut r = Rule::default();
            let row = |s: &mut Self, p: &mut usize, less: usize| -> Option<Vec<u16>> {
                let k = (s.d.u16(*p) as usize).checked_sub(less)?;
                let v = if glyphs { s.glyphs(*p + 2, k)? } else { s.words(*p + 2, k)? };
                *p += 2 + k * 2;
                Some(v)
            };
            if chain {
                r.back = row(self, &mut p, 0)?;
                r.input = row(self, &mut p, 1)?;
                r.ahead = row(self, &mut p, 0)?;
                let k = self.d.u16(p) as usize;
                r.acts = self.acts(p + 2, k, r.input.len() + 1)?;
            } else {
                let (k, a) = ((self.d.u16(p) as usize).checked_sub(1)?, self.d.u16(p + 2) as usize);
                r.input = if glyphs { self.glyphs(p + 4, k)? } else { self.words(p + 4, k)? };
                r.acts = self.acts(p + 4 + k * 2, a, k + 1)?;
            }
            v.push(r);
        }
        Some(v)
    }
    fn context(&mut self, o: usize, chain: bool) -> Option<Sub> {
        let d = self.d;
        let off = |at: usize| o + d.u16(at) as usize;
        Some(match (d.u16(o), chain) {
            (1, _) => {
                let c = self.cover(off(o + 2))?;
                if d.u16(o + 4) as usize != c.len() {
                    return None;
                }
                let mut v = Vec::new();
                for (i, g) in c.into_iter().enumerate() {
                    let at = o + 6 + i * 2;
                    v.push((g, if d.u16(at) == 0 { Vec::new() } else { self.rules(off(at), chain, true)? }));
                }
                Sub::Rules(v)
            }
            (2, _) => {
                let cover = self.cover(off(o + 2))?;
                let k = if chain { 3 } else { 1 };
                let mut c = Vec::new();
                for i in 0..k {
                    c.push(if d.u16(o + 4 + i * 2) == 0 { Classes::default() } else { self.classes(off(o + 4 + i * 2))? });
                }
                let (n, at) = (d.u16(o + 4 + k * 2) as usize, o + 6 + k * 2);
                self.list(n, at, 2)?;
                let mut sets = Vec::new();
                for i in 0..n {
                    sets.push(if d.u16(at + i * 2) == 0 { Vec::new() } else { self.rules(off(at + i * 2), chain, false)? });
                }
                let ahead = if chain { c.pop()? } else { Classes::default() };
                let input = c.pop()?;
                Sub::Classed { cover, back: c.pop().unwrap_or_default(), input, ahead, sets }
            }
            (3, true) => {
                let mut p = o + 2;
                let mut all = Vec::new();
                for _ in 0..3 {
                    let n = d.u16(p) as usize;
                    all.push(self.covers(o, p + 2, n)?);
                    p += 2 + n * 2;
                }
                let (ahead, input, back) = (all.pop()?, all.pop()?, all.pop()?);
                if input.is_empty() {
                    return None;
                }
                Sub::Covers { acts: self.acts(p + 2, d.u16(p) as usize, input.len())?, back, input, ahead }
            }
            (3, false) => {
                let (n, a) = (d.u16(o + 2) as usize, d.u16(o + 4) as usize);
                let input = self.covers(o, o + 6, n)?;
                if n == 0 {
                    return None;
                }
                Sub::Covers { back: vec![], input, ahead: vec![], acts: self.acts(o + 6 + n * 2, a, n)? }
            }
            _ => return None,
        })
    }
    fn swap(&mut self, kind: u16, o: usize) -> Option<Sub> {
        let d = self.d;
        let off = |at: usize| o + d.u16(at) as usize;
        Some(match kind {
            1 => {
                let c = self.cover(off(o + 2))?;
                match d.u16(o) {
                    1 => {
                        let v: Vec<(u16, u16)> = c.into_iter().map(|g| (g, g.wrapping_add(d.u16(o + 4)))).collect();
                        if v.iter().any(|x| x.1 as usize >= self.n) {
                            return None;
                        }
                        Sub::Single(v)
                    }
                    2 if d.u16(o + 4) as usize == c.len() => {
                        let g = self.glyphs(o + 6, c.len())?;
                        Sub::Single(c.into_iter().zip(g).collect())
                    }
                    _ => return None,
                }
            }
            2 | 3 => {
                let c = self.cover(off(o + 2))?;
                if d.u16(o) != 1 || d.u16(o + 4) as usize != c.len() {
                    return None;
                }
                let mut v = Vec::new();
                for (i, g) in c.into_iter().enumerate() {
                    let at = off(o + 6 + i * 2);
                    v.push((g, self.glyphs(at + 2, d.u16(at) as usize)?));
                }
                if kind == 2 { Sub::Multiple(v) } else { Sub::Alternate(v) }
            }
            4 => {
                let c = self.cover(off(o + 2))?;
                if d.u16(o) != 1 || d.u16(o + 4) as usize != c.len() {
                    return None;
                }
                let mut v = Vec::new();
                for (i, g) in c.into_iter().enumerate() {
                    let set = off(o + 6 + i * 2);
                    let n = d.u16(set) as usize;
                    self.list(n, set + 2, 2)?;
                    let mut row = Vec::new();
                    for k in 0..n {
                        let at = set + d.u16(set + 2 + k * 2) as usize;
                        let more = (d.u16(at + 2) as usize).checked_sub(1)?;
                        let lig = self.glyphs(at, 1)?[0];
                        row.push((self.glyphs(at + 4, more)?, lig));
                    }
                    v.push((g, row));
                }
                Sub::Ligature(v)
            }
            5 | 6 => self.context(o, kind == 6)?,
            8 => {
                let c = self.cover(off(o + 2))?;
                if d.u16(o) != 1 {
                    return None;
                }
                let n = d.u16(o + 4) as usize;
                let back = self.covers(o, o + 6, n)?;
                let p = o + 6 + n * 2;
                let m = d.u16(p) as usize;
                let ahead = self.covers(o, p + 2, m)?;
                let p = p + 2 + m * 2;
                if d.u16(p) as usize != c.len() {
                    return None;
                }
                let g = self.glyphs(p + 2, c.len())?;
                Sub::Reverse { back, ahead, map: c.into_iter().zip(g).collect() }
            }
            _ => return None,
        })
    }
    fn change(&self, at: usize) -> f32 {
        // A table that says how a number changes with the weight.
        match self.font {
            Some(f) if self.d.u16(at + 4) == 0x8000 => f.var.as_ref().map_or(0.0, |v| v.store(self.store, self.d.u16(at) as usize, self.d.u16(at + 2) as usize)),
            _ => 0.0,
        }
    }
    fn anchor(&self, at: usize) -> Option<Place> {
        let d = self.d;
        if !d.has(at, 6) || !(1..=3).contains(&d.u16(at)) {
            return None;
        }
        let (mut x, mut y) = (d.i16(at + 2) as f32, d.i16(at + 4) as f32);
        if d.u16(at) == 3 && self.font.is_some_and(|f| f.is_moved()) {
            for (k, v) in [(6, &mut x), (8, &mut y)] {
                if d.u16(at + k) != 0 {
                    *v += self.change(at + d.u16(at + k) as usize);
                }
            }
        }
        Some((x, y))
    }
    fn value(&self, base: usize, mut at: usize, f: u16) -> [f32; 3] {
        let mut v = [0.0; 4];
        for (i, v) in v.iter_mut().enumerate() {
            if f & (1 << i) != 0 {
                *v = self.d.i16(at) as f32;
                at += 2;
            }
        }
        if self.font.is_some_and(|f| f.is_moved()) {
            for (i, v) in v.iter_mut().enumerate() {
                if f & (16 << i) != 0 {
                    let o = self.d.u16(at) as usize;
                    if o != 0 {
                        *v += self.change(base + o);
                    }
                    at += 2;
                }
            }
        }
        [v[0], v[1], v[2]]
    }
    fn places(&mut self, kind: u16, o: usize) -> Option<Sub> {
        let d = self.d;
        let off = |at: usize| o + d.u16(at) as usize;
        Some(match kind {
            1 => {
                let c = self.cover(off(o + 2))?;
                let f = d.u16(o + 4);
                let size = f.count_ones() as usize * 2;
                match d.u16(o) {
                    1 => { let v = self.value(o, o + 6, f); Sub::Shift(c.into_iter().map(|g| (g, v)).collect()) }
                    2 if d.u16(o + 6) as usize == c.len() && d.has(o + 8, size * c.len()) => Sub::Shift(c.into_iter().enumerate().map(|(i, g)| (g, self.value(o, o + 8 + i * size, f))).collect()),
                    _ => return None,
                }
            }
            2 => Sub::Other,
            3 => {
                let c = self.cover(off(o + 2))?;
                if d.u16(o + 4) as usize != c.len() {
                    return None;
                }
                let one = |s: &Self, at: usize| if d.u16(at) == 0 { None } else { s.anchor(o + d.u16(at) as usize) };
                Sub::Joints(c.into_iter().enumerate().map(|(i, g)| (g, (one(self, o + 6 + i * 4), one(self, o + 8 + i * 4)))).collect())
            }
            4..=6 => {
                let (marks, bases) = (self.cover(off(o + 2))?, self.cover(off(o + 4))?);
                let classes = d.u16(o + 6) as usize;
                let (ma, ba) = (off(o + 8), off(o + 10));
                if d.u16(o) != 1 || d.u16(ma) as usize != marks.len() || d.u16(ba) as usize != bases.len() {
                    return None;
                }
                self.list(marks.len(), ma + 2, 4)?;
                let mut m = Vec::new();
                for (i, g) in marks.into_iter().enumerate() {
                    let r = ma + 2 + i * 4;
                    if d.u16(r) as usize >= classes {
                        return None;
                    }
                    m.push((g, (d.u16(r), self.anchor(ma + d.u16(r + 2) as usize)?)));
                }
                let rows = |s: &mut Self, base: usize, at: usize, n: usize| -> Option<Vec<Vec<Option<Place>>>> {
                    s.list(n * classes, at, 2)?;
                    let mut all = Vec::with_capacity(n);
                    for r in 0..n {
                        let mut row = Vec::with_capacity(classes);
                        for c in 0..classes {
                            let a = d.u16(at + (r * classes + c) * 2) as usize;
                            row.push(if a == 0 { None } else { Some(s.anchor(base + a)?) });
                        }
                        all.push(row);
                    }
                    Some(all)
                };
                let mut b = Vec::new();
                for (i, g) in bases.into_iter().enumerate() {
                    if kind == 5 {
                        let l = ba + d.u16(ba + 2 + i * 2) as usize;
                        let n = d.u16(l) as usize;
                        b.push((g, rows(self, l, l + 2, n)?));
                    } else {
                        b.push((g, rows(self, ba, ba + 2 + i * classes * 2, 1)?));
                    }
                }
                Sub::Marks { marks: m, bases: b, to_mark: kind == 6 }
            }
            7 | 8 => self.context(o, kind == 8)?,
            _ => return None,
        })
    }
}

impl Layout {
    /// `Some(empty)` when the font has no such table, `None` when it is damaged.
    pub fn read(font: &Font, places: bool) -> Option<Layout> {
        let d = font.table(if places { b"GPOS" } else { b"GSUB" });
        let mut out = Layout::default();
        if d.is_empty() {
            return Some(out);
        }
        if d.u16(0) != 1 {
            return None;
        }
        let gdef = font.table(b"GDEF");
        let store = if gdef.u32(0) >= 0x10003 && gdef.u32(14) != 0 { gdef.at(gdef.u32(14) as usize) } else { Data(&[]) };
        let mut r = Reader { d, n: font.n, left: 3_000_000, font: Some(font), store };
        let (s, f, l) = (d.u16(4) as usize, d.u16(6) as usize, d.u16(8) as usize);
        let (n, ext) = (d.u16(l) as usize, if places { 9 } else { 7 });
        r.list(n, l + 2, 2)?;
        for i in 0..n {
            let at = l + d.u16(l + 2 + i * 2) as usize;
            let (mut kind, flag, m) = (d.u16(at), d.u16(at + 2), d.u16(at + 4) as usize);
            r.list(m, at + 6, 2)?;
            let mut k = Lookup { flag, filter: (flag & 0x10 != 0).then(|| d.u16(at + 6 + m * 2)), ..Lookup::default() };
            let first = kind;
            for j in 0..m {
                let mut o = at + d.u16(at + 6 + j * 2) as usize;
                if first == ext {
                    if d.u16(o) != 1 || !d.has(o, 8) || (j > 0 && d.u16(o + 2) != kind) {
                        return None;
                    }
                    kind = d.u16(o + 2);
                    o = o.checked_add(d.u32(o + 4) as usize)?;
                }
                if !d.has(o, 4) {
                    return None;
                }
                k.subs.push(if places { r.places(kind, o)? } else { r.swap(kind, o)? });
                k.at.push(o as u32);
            }
            k.kind = kind;
            out.lookups.push(k);
        }
        // Rules that name a lookup which is not there
        let count = out.lookups.len() as u16;
        let good = |a: &Vec<(u16, u16)>| a.iter().all(|x| x.1 < count);
        for k in &out.lookups {
            for s in &k.subs {
                let ok = match s {
                    Sub::Rules(v) => v.iter().all(|x| x.1.iter().all(|r| good(&r.acts))),
                    Sub::Classed { sets, .. } => sets.iter().all(|x| x.iter().all(|r| good(&r.acts))),
                    Sub::Covers { acts, .. } => good(acts),
                    _ => true,
                };
                if !ok {
                    return None;
                }
            }
        }
        let n = d.u16(f) as usize;
        r.list(n, f + 2, 6)?;
        for i in 0..n {
            let at = f + d.u16(f + 6 + i * 6) as usize;
            let v = r.words(at + 4, d.u16(at + 2) as usize)?;
            if v.iter().any(|x| *x >= count) {
                return None;
            }
            out.features.push((d.tag(f + 2 + i * 6), v));
        }
        let features = n as u16;
        let n = d.u16(s) as usize;
        r.list(n, s + 2, 6)?;
        for i in 0..n {
            let at = s + d.u16(s + 6 + i * 6) as usize;
            let mut langs = Vec::new();
            let mut lang = |r: &mut Reader, tag: Tag, o: usize| -> Option<()> {
                let must = d.u16(o + 2);
                let v = r.words(o + 6, d.u16(o + 4) as usize)?;
                if v.iter().any(|x| *x >= features) || (must != 0xFFFF && must >= features) {
                    return None;
                }
                langs.push((tag, (must != 0xFFFF).then_some(must), v));
                Some(())
            };
            if d.u16(at) != 0 {
                lang(&mut r, [0; 4], at + d.u16(at) as usize)?;
            }
            let m = d.u16(at + 2) as usize;
            r.list(m, at + 4, 6)?;
            for k in 0..m {
                lang(&mut r, d.tag(at + 4 + k * 6), at + d.u16(at + 8 + k * 6) as usize)?;
            }
            out.scripts.push(Script { tag: d.tag(s + 2 + i * 6), langs });
        }
        Some(out)
    }
    pub fn script(&self, want: &[Tag]) -> Option<&Script> {
        want.iter().find_map(|t| self.scripts.iter().find(|s| &s.tag == t))
    }
    /// The lookups behind some features, in the order in which they work.
    pub fn of(&self, want: &[Tag], features: &[Tag]) -> Vec<u16> {
        let Some(s) = self.script(want) else { return Vec::new() };
        let Some((_, must, list)) = s.langs.first() else { return Vec::new() };
        let mut v: Vec<u16> = list.iter().filter(|f| features.contains(&self.features[**f as usize].0)).chain(must.iter()).flat_map(|f| self.features[*f as usize].1.iter().copied()).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
    pub fn feature(&self, t: &Tag) -> Vec<u16> {
        let mut v: Vec<u16> = self.features.iter().filter(|f| &f.0 == t).flat_map(|f| f.1.iter().copied()).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

/// What kind of glyph: 1 letter, 2 ligature, 3 mark, 4 part.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kinds {
    pub kind: Classes,
    pub attach: Classes,
    pub sets: Vec<Vec<u16>>,
}
impl Kinds {
    pub fn read(font: &Font) -> Option<Kinds> {
        let d = font.table(b"GDEF");
        let mut k = Kinds::default();
        if d.is_empty() {
            return Some(k);
        }
        if d.u16(0) != 1 {
            return None;
        }
        let mut r = Reader { d, n: font.n, left: 1_000_000, font: None, store: Data(&[]) };
        if d.u16(4) != 0 {
            k.kind = r.classes(d.u16(4) as usize)?;
        }
        if d.u16(10) != 0 {
            k.attach = r.classes(d.u16(10) as usize)?;
        }
        if d.u16(2) >= 2 && d.u16(12) != 0 {
            let o = d.u16(12) as usize;
            let n = d.u16(o + 2) as usize;
            r.list(n, o + 4, 4)?;
            for i in 0..n {
                k.sets.push(r.cover(o + d.u32(o + 4 + i * 4) as usize)?);
            }
        }
        Some(k)
    }
    pub fn write(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let sets = !self.sets.is_empty();
        out.p16(1);
        out.p16(if sets { 2 } else { 0 });
        let head = if sets { 14 } else { 12 };
        let a = class_table(&self.kind);
        let b = class_table(&self.attach);
        out.p16(head);
        out.p16(0);
        out.p16(0);
        out.p16(if self.attach.0.is_empty() { 0 } else { head + a.len() as u16 });
        let used = head as usize + a.len() + if self.attach.0.is_empty() { 0 } else { b.len() };
        if sets {
            out.p16(used as u16);
        }
        out.extend(a);
        if !self.attach.0.is_empty() {
            out.extend(b);
        }
        if sets {
            out.p16(1);
            out.p16(self.sets.len() as u16);
            let (mut off, mut body) = (4 + self.sets.len() * 4, Vec::new());
            for s in &self.sets {
                out.p32(off as u32);
                let c = cover_table(s);
                off += c.len();
                body.extend(c);
            }
            out.extend(body);
        }
        out
    }
}

pub fn cover_table(g: &[u16]) -> Vec<u8> {
    let mut runs: Vec<(u16, u16, u16)> = Vec::new();
    for (i, &g) in g.iter().enumerate() {
        match runs.last_mut() {
            Some(r) if r.1 + 1 == g => r.1 = g,
            _ => runs.push((g, g, i as u16)),
        }
    }
    let mut o = Vec::new();
    if runs.len() * 3 < g.len() {
        o.p16(2);
        o.p16(runs.len() as u16);
        runs.iter().for_each(|r| { o.p16(r.0); o.p16(r.1); o.p16(r.2) });
    } else {
        o.p16(1);
        o.p16(g.len() as u16);
        g.iter().for_each(|g| o.p16(*g));
    }
    o
}
fn class_table(c: &Classes) -> Vec<u8> {
    let mut runs: Vec<(u16, u16, u16)> = Vec::new();
    for &(g, k) in &c.0 {
        match runs.last_mut() {
            Some(r) if r.1 + 1 == g && r.2 == k => r.1 = g,
            _ => runs.push((g, g, k)),
        }
    }
    let mut o = Vec::new();
    o.p16(2);
    o.p16(runs.len() as u16);
    runs.iter().for_each(|r| { o.p16(r.0); o.p16(r.1); o.p16(r.2) });
    o
}

/// Builds a table with places that point forward to parts which are written once.
#[derive(Default)]
struct Block {
    head: Vec<u8>,
    /// Which place in the head points to which part; the place counts from `base`.
    to: Vec<(usize, usize)>,
    parts: Vec<Vec<u8>>,
}
impl Block {
    fn point(&mut self, part: Vec<u8>) {
        let i = self.parts.iter().position(|p| *p == part).unwrap_or_else(|| { self.parts.push(part); self.parts.len() - 1 });
        self.to.push((self.head.len(), i));
        self.head.p16(0);
    }
    fn done(mut self) -> Option<Vec<u8>> {
        let mut at = Vec::new();
        let mut off = self.head.len();
        for p in &self.parts {
            at.push(off);
            off += p.len();
        }
        for (place, i) in &self.to {
            let v = u16::try_from(at[*i]).ok()?;
            self.head[*place..*place + 2].copy_from_slice(&v.to_be_bytes());
        }
        self.parts.iter().for_each(|p| self.head.extend(p));
        Some(self.head)
    }
}
fn rule_set(v: &[Rule]) -> Option<Vec<u8>> {
    let mut b = Block::default();
    b.head.p16(v.len() as u16);
    for r in v {
        let mut o = Vec::new();
        for (row, more) in [(&r.back, 0), (&r.input, 1), (&r.ahead, 0)] {
            o.p16(row.len() as u16 + more);
            row.iter().for_each(|g| o.p16(*g));
        }
        o.p16(r.acts.len() as u16);
        r.acts.iter().for_each(|a| { o.p16(a.0); o.p16(a.1) });
        b.point(o);
    }
    b.done()
}
fn anchor(p: Place) -> Vec<u8> {
    let mut o = Vec::new();
    o.p16(1);
    o.pi(crate::num::unit(p.0));
    o.pi(crate::num::unit(p.1));
    o
}
impl Sub {
    /// The kind of lookup that this part belongs to, in GSUB. Places are always kind 4, 5 or 6 of GPOS.
    pub fn kind(&self) -> u16 {
        match self {
            Sub::Single(_) => 1,
            Sub::Multiple(_) => 2,
            Sub::Alternate(_) => 3,
            Sub::Ligature(_) => 4,
            Sub::Rules(_) | Sub::Classed { .. } | Sub::Covers { .. } => 6,
            Sub::Reverse { .. } => 8,
            Sub::Marks { to_mark: true, .. } => 6,
            Sub::Marks { bases, .. } => if bases.iter().any(|b| b.1.len() > 1) { 5 } else { 4 },
            _ => 0,
        }
    }
    /// `None`: too large for one part.
    pub fn write(&self) -> Option<Vec<u8>> {
        let mut b = Block::default();
        let keys = |v: &mut dyn Iterator<Item = u16>| cover_table(&v.collect::<Vec<_>>());
        match self {
            Sub::Single(v) => {
                b.head.p16(2);
                b.point(keys(&mut v.iter().map(|x| x.0)));
                b.head.p16(v.len() as u16);
                v.iter().for_each(|x| b.head.p16(x.1));
            }
            Sub::Multiple(v) | Sub::Alternate(v) => {
                b.head.p16(1);
                b.point(keys(&mut v.iter().map(|x| x.0)));
                b.head.p16(v.len() as u16);
                for x in v {
                    let mut o = Vec::new();
                    o.p16(x.1.len() as u16);
                    x.1.iter().for_each(|g| o.p16(*g));
                    b.point(o);
                }
            }
            Sub::Ligature(v) => {
                b.head.p16(1);
                b.point(keys(&mut v.iter().map(|x| x.0)));
                b.head.p16(v.len() as u16);
                for x in v {
                    let mut s = Block::default();
                    s.head.p16(x.1.len() as u16);
                    for (more, lig) in &x.1 {
                        let mut o = Vec::new();
                        o.p16(*lig);
                        o.p16(more.len() as u16 + 1);
                        more.iter().for_each(|g| o.p16(*g));
                        s.point(o);
                    }
                    b.point(s.done()?);
                }
            }
            Sub::Rules(v) => {
                b.head.p16(1);
                b.point(keys(&mut v.iter().map(|x| x.0)));
                b.head.p16(v.len() as u16);
                for x in v {
                    if x.1.is_empty() { b.head.p16(0) } else { b.point(rule_set(&x.1)?) }
                }
            }
            Sub::Classed { cover, back, input, ahead, sets } => {
                b.head.p16(2);
                b.point(cover_table(cover));
                for c in [back, input, ahead] {
                    b.point(class_table(c));
                }
                b.head.p16(sets.len() as u16);
                for s in sets {
                    if s.is_empty() { b.head.p16(0) } else { b.point(rule_set(s)?) }
                }
            }
            Sub::Covers { back, input, ahead, acts } => {
                b.head.p16(3);
                for row in [back, input, ahead] {
                    b.head.p16(row.len() as u16);
                    row.iter().for_each(|c| b.point(cover_table(c)));
                }
                b.head.p16(acts.len() as u16);
                acts.iter().for_each(|a| { b.head.p16(a.0); b.head.p16(a.1) });
            }
            Sub::Reverse { back, ahead, map } => {
                b.head.p16(1);
                b.point(keys(&mut map.iter().map(|x| x.0)));
                for row in [back, ahead] {
                    b.head.p16(row.len() as u16);
                    row.iter().for_each(|c| b.point(cover_table(c)));
                }
                b.head.p16(map.len() as u16);
                map.iter().for_each(|x| b.head.p16(x.1));
            }
            Sub::Marks { marks, bases, .. } => {
                let classes = marks.iter().map(|m| m.1 .0 + 1).max()?;
                b.head.p16(1);
                b.point(keys(&mut marks.iter().map(|x| x.0)));
                b.point(keys(&mut bases.iter().map(|x| x.0)));
                b.head.p16(classes);
                let mut m = Block::default();
                m.head.p16(marks.len() as u16);
                for (_, (c, p)) in marks {
                    m.head.p16(*c);
                    m.point(anchor(*p));
                }
                b.point(m.done()?);
                let row = |s: &mut Block, r: &Vec<Option<Place>>| (0..classes as usize).for_each(|c| match r.get(c).copied().flatten() { Some(p) => s.point(anchor(p)), None => s.head.p16(0) });
                let mut s = Block::default();
                s.head.p16(bases.len() as u16);
                if self.kind() == 5 {
                    for x in bases {
                        let mut l = Block::default();
                        l.head.p16(x.1.len() as u16);
                        x.1.iter().for_each(|r| row(&mut l, r));
                        s.point(l.done()?);
                    }
                } else {
                    bases.iter().for_each(|x| x.1.iter().take(1).for_each(|r| row(&mut s, r)));
                }
                b.point(s.done()?);
            }
            Sub::Shift(_) | Sub::Joints(_) | Sub::Other => return None,
        }
        b.done()
    }
}

/// Stands in `Lookup::at` for a part that is written anew.
const WRITTEN: u32 = u32::MAX;
/// A new table: the lookups of the first font unchanged, new ones behind them.
#[derive(Default, Clone)]
pub struct NewLayout {
    pub places: bool,
    /// The old table as it was, and its lookups: only where their parts stand is used.
    pub old: Vec<u8>,
    pub old_lookups: Vec<Lookup>,
    pub new: Vec<Lookup>,
    /// For each script and language: the features and their lookups. The flag: always on.
    pub scripts: Vec<(Tag, Vec<(Tag, Vec<(Tag, Vec<u16>, bool)>)>)>,
}
impl NewLayout {
    pub fn from(font: &Font, l: Layout, places: bool) -> NewLayout {
        let get = |f: u16, must: bool| (l.features[f as usize].0, l.features[f as usize].1.clone(), must);
        NewLayout {
            places,
            old: font.table(if places { b"GPOS" } else { b"GSUB" }).0.to_vec(),
            scripts: l.scripts.iter().map(|s| (s.tag, s.langs.iter().map(|(t, must, f)| (*t, must.iter().map(|f| get(*f, true)).chain(f.iter().map(|f| get(*f, false))).collect())).collect())).collect(),
            old_lookups: l.lookups,
            new: Vec::new(),
        }
    }
    pub fn count(&self) -> u16 {
        (self.old_lookups.len() + self.new.len()) as u16
    }
    pub fn remove(&mut self, tags: &[Tag]) {
        self.scripts.iter_mut().for_each(|s| s.1.iter_mut().for_each(|l| l.1.retain(|f| !tags.contains(&f.0))));
    }
    /// Puts lookups behind a feature, in one script or in all.
    pub fn add(&mut self, script: Option<Tag>, tag: Tag, lookups: &[u16]) {
        for s in self.scripts.iter_mut().filter(|s| script.is_none_or(|t| t == s.0)) {
            for l in &mut s.1 {
                match l.1.iter_mut().find(|f| f.0 == tag) {
                    Some(f) => { f.1.extend(lookups); f.1.sort_unstable(); f.1.dedup() }
                    None => l.1.push((tag, lookups.to_vec(), false)),
                }
            }
        }
    }
    /// Makes sure that a script is there. A new one starts with the features of the general one.
    pub fn need(&mut self, tag: Tag) {
        if self.scripts.iter().any(|s| s.0 == tag) {
            return;
        }
        let like = [*b"DFLT", *b"latn"].iter().find_map(|t| self.scripts.iter().find(|s| s.0 == *t)).and_then(|s| s.1.first().map(|l| l.1.clone())).unwrap_or_default();
        self.scripts.push((tag, vec![([0; 4], like)]));
    }
    /// Some accents were moved sideways: their points for the place over a letter move along.
    pub fn slide(&mut self, by: &BTreeMap<u16, f32>) {
        for l in &mut self.old_lookups {
            let kind = l.kind;
            let hit = |s: &Sub| matches!(s, Sub::Marks { marks, bases, .. } if marks.iter().any(|m| by.contains_key(&m.0)) || bases.iter().any(|b| by.contains_key(&b.0)));
            if !l.subs.iter().any(hit) { continue; }
            let (subs, at) = (core::mem::take(&mut l.subs), core::mem::take(&mut l.at));
            for (mut s, a) in subs.into_iter().zip(at) {
                if !hit(&s) { l.subs.push(s); l.at.push(a); continue; }
                if let Sub::Marks { marks, bases, .. } = &mut s {
                    for m in marks.iter_mut() { if let Some(d) = by.get(&m.0) { m.1 .1 .0 += d; } }
                    for b in bases.iter_mut() { if let Some(d) = by.get(&b.0) { b.1.iter_mut().flatten().flatten().for_each(|p| p.0 += d); } }
                    // Joined letters with one part only: a second part keeps the kind of the table readable.
                    if kind == 5 && bases.iter().all(|b| b.1.len() < 2) { if let Some(b) = bases.first_mut() { if let Some(r) = b.1.first().cloned() { b.1.push(r); } } }
                }
                // Too large for one part of the table: two halves do the same.
                let mut wait = vec![s];
                while let Some(s) = wait.pop() {
                    match s {
                        Sub::Marks { marks, mut bases, to_mark } if bases.len() > 1 && (Sub::Marks { marks: marks.clone(), bases: bases.clone(), to_mark }).write().is_none() => {
                            let more = bases.split_off(bases.len() / 2);
                            wait.push(Sub::Marks { marks: marks.clone(), bases: more, to_mark });
                            wait.push(Sub::Marks { marks, bases, to_mark });
                        }
                        s => { l.subs.push(s); l.at.push(WRITTEN); }
                    }
                }
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        self.scripts.iter().all(|s| s.1.iter().all(|l| l.1.is_empty()))
    }
    /// `None`: more rules than such a table can hold.
    pub fn write(&self) -> Option<Vec<u8>> {
        let mut scripts = self.scripts.clone();
        scripts.sort_by_key(|s| s.0);
        let mut features: Vec<(Tag, Vec<u16>)> = scripts.iter().flat_map(|s| s.1.iter().flat_map(|l| l.1.iter().map(|f| (f.0, f.1.clone())))).collect();
        features.sort();
        features.dedup();
        let number = |f: &(Tag, Vec<u16>, bool)| features.binary_search_by(|x| (&x.0, &x.1).cmp(&(&f.0, &f.1))).unwrap_or(0) as u16;
        let mut s = Block::default();
        s.head.p16(scripts.len() as u16);
        for (tag, langs) in &scripts {
            let mut b = Block::default();
            let lang = |l: &Vec<(Tag, Vec<u16>, bool)>| {
                let mut o = Vec::new();
                o.p16(0);
                o.p16(l.iter().find(|f| f.2).map_or(0xFFFF, number));
                let mut v: Vec<u16> = l.iter().filter(|f| !f.2).map(number).collect();
                v.sort_unstable();
                v.dedup();
                o.p16(v.len() as u16);
                v.iter().for_each(|x| o.p16(*x));
                o
            };
            match langs.iter().find(|l| l.0 == [0; 4]) { Some(l) => b.point(lang(&l.1)), None => b.head.p16(0) }
            let mut more: Vec<_> = langs.iter().filter(|l| l.0 != [0; 4]).collect();
            more.sort_by_key(|l| l.0);
            b.head.p16(more.len() as u16);
            for l in more {
                b.head.extend(l.0);
                b.point(lang(&l.1));
            }
            s.head.extend(tag);
            s.point(b.done()?);
        }
        let mut f = Block::default();
        f.head.p16(features.len() as u16);
        for (tag, l) in &features {
            f.head.extend(tag);
            let mut o = Vec::new();
            o.p16(0);
            o.p16(l.len() as u16);
            l.iter().for_each(|x| o.p16(*x));
            // Never shared: some readers do not like two features in one place.
            f.to.push((f.head.len(), f.parts.len()));
            f.parts.push(o);
            f.head.p16(0);
        }
        let (s, f) = (s.done()?, f.done()?);
        let mut out = Vec::new();
        let at = 10 + s.len() + f.len();
        out.p32(0x10000);
        out.p16(10);
        out.p16(u16::try_from(10 + s.len()).ok()?);
        out.p16(u16::try_from(at).ok()?);
        out.extend(s);
        out.extend(f);
        // Every part stands behind a 32-bit distance, so nothing is ever too far away.
        let mut blobs: Vec<Vec<u8>> = Vec::new();
        let mut list = Vec::new();
        let mut body: Vec<u8> = Vec::new();
        let n = self.count() as usize;
        list.p16(n as u16);
        let mut jumps: Vec<(usize, Result<usize, u32>)> = Vec::new();
        let head = 2 + n * 2;
        for (i, l) in self.old_lookups.iter().chain(&self.new).enumerate() {
            list.p16(u16::try_from(head + body.len()).ok()?);
            let old = i < self.old_lookups.len();
            let m = if old { l.at.len() } else { l.subs.len() };
            body.p16(if self.places { 9 } else { 7 });
            body.p16(if l.filter.is_some() { l.flag } else { l.flag & !0x10 });
            body.p16(m as u16);
            let first = 6 + m * 2 + if l.filter.is_some() { 2 } else { 0 };
            (0..m).for_each(|k| body.p16((first + k * 8) as u16));
            if let Some(x) = l.filter {
                body.p16(x);
            }
            for k in 0..m {
                jumps.push((at + head + body.len(), if old && l.at[k] != WRITTEN { Err(l.at[k]) } else { blobs.push(l.subs[k].write()?); Ok(blobs.len() - 1) }));
                body.p16(1);
                body.p16(l.kind);
                body.p32(0);
            }
        }
        out.extend(list);
        out.extend(body);
        let mut places = Vec::new();
        for b in &blobs {
            places.push(out.len());
            out.extend(b);
        }
        while out.len() % 4 != 0 {
            out.push(0);
        }
        let old = out.len();
        out.extend(&self.old);
        for (from, to) in jumps {
            let to = match to { Ok(i) => places[i], Err(o) => old + o as usize };
            out[from + 4..from + 8].copy_from_slice(&((to - from) as u32).to_be_bytes());
        }
        Some(out)
    }
}
