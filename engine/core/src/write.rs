//! Writes the new font: all glyphs, the list of characters, names, sizes and checksums. Always TrueType outlines, the kind that every program reads.
use crate::font::{parts, Font};
use crate::layout::{Kinds, NewLayout};
use crate::outline::Outline;
use crate::read::{fault, Data, Fault, Put, Tag};
use alloc::{collections::{BTreeMap, BTreeSet}, string::String, vec, vec::Vec};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Body {
    /// The bytes of this glyph of the first font, unchanged, with its hints.
    Old(u16),
    /// A place in the store of new shapes.
    New(u32, u32),
}
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub body: Body,
    pub adv: u16,
    pub lsb: i16,
}
pub struct Build<'a> {
    pub base: &'a Font,
    pub glyphs: Vec<Glyph>,
    pub store: Vec<u8>,
    pub cmap: BTreeMap<u32, u16>,
    /// Glyphs that are parts of others, and where their old shape went when they got a new one.
    pub parts: BTreeSet<u16>,
    pub moved: BTreeMap<u16, u16>,
    pub hints: bool,
    pub most: (u16, u16),
}
pub struct Names {
    pub family: String,
    /// The same name in Arabic letters, or "".
    pub arabic: String,
    pub bold: bool,
    pub italic: bool,
    pub copyright: String,
    pub trademark: String,
    pub licence: String,
    pub address: String,
    pub about: String,
    pub version: String,
}
impl Names {
    pub fn style(&self) -> &'static str {
        ["Regular", "Bold", "Italic", "Bold Italic"][self.bold as usize + self.italic as usize * 2]
    }
    pub fn file(&self) -> String {
        let f: String = self.family.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        alloc::format!("{f}-{}", self.style().replace(' ', ""))
    }
}
/// All measures of the finished style, in units.
pub struct Measures {
    /// Units of the result, and the size of the letters against the numbers in the old file.
    pub em: f32,
    pub size: f32,
    pub cell: f32,
    pub top: f32,
    pub bottom: f32,
    pub slant: f32,
    pub embedding: u16,
}

impl<'a> Build<'a> {
    pub fn count(&self) -> usize {
        self.glyphs.len()
    }
    fn body(&mut self, o: &Outline, overlaps: bool) -> (Body, i16) {
        let a = self.store.len();
        let lsb = o.encode(&mut self.store, overlaps);
        self.most = (self.most.0.max(o.p.len() as u16), self.most.1.max(o.ends.len() as u16));
        (Body::New(a as u32, (self.store.len() - a) as u32), lsb)
    }
    pub fn push(&mut self, o: &Outline, adv: f32, overlaps: bool) -> Result<u16, Fault> {
        if self.glyphs.len() >= 65535 {
            return fault("too_many_glyphs", 65535);
        }
        let (body, lsb) = self.body(o, overlaps);
        self.glyphs.push(Glyph { body, adv: crate::num::round(adv).clamp(0.0, 65535.0) as u16, lsb });
        Ok(self.glyphs.len() as u16 - 1)
    }
    /// Before a glyph gets a new shape: others that are built with it keep the old one.
    fn free(&mut self, g: u16) -> Result<(), Fault> {
        if self.parts.contains(&g) && !self.moved.contains_key(&g) {
            if self.glyphs.len() >= 65535 {
                return fault("too_many_glyphs", 65535);
            }
            self.moved.insert(g, self.glyphs.len() as u16);
            // Only a part of others now: it has no width of its own.
            self.glyphs.push(Glyph { adv: 0, ..self.glyphs[g as usize] });
        }
        Ok(())
    }
    pub fn replace(&mut self, g: u16, o: &Outline, adv: f32, overlaps: bool) -> Result<(), Fault> {
        self.free(g)?;
        let (body, lsb) = self.body(o, overlaps);
        self.glyphs[g as usize] = Glyph { body, adv: crate::num::round(adv).clamp(0.0, 65535.0) as u16, lsb };
        Ok(())
    }
    pub fn take(&mut self, g: u16, from: Glyph) -> Result<(), Fault> {
        self.free(g)?;
        self.glyphs[g as usize] = from;
        Ok(())
    }
    /// Gives a character a new shape. Its glyph stays when no other character uses it, so that all rules still find it.
    pub fn set(&mut self, c: u32, users: &BTreeMap<u16, u16>, o: &Outline, adv: f32, overlaps: bool) -> Result<u16, Fault> {
        match self.cmap.get(&c) {
            Some(&g) if users.get(&g).copied().unwrap_or(0) < 2 => { self.replace(g, o, adv, overlaps)?; Ok(g) }
            _ => { let g = self.push(o, adv, overlaps)?; self.cmap.insert(c, g); Ok(g) }
        }
    }

    pub fn write(&self, n: &Names, m: &Measures, swap: Option<&NewLayout>, place: Option<&NewLayout>, kinds: &Kinds) -> Result<Vec<u8>, Fault> {
        let count = self.glyphs.len();
        let mut glyf: Vec<u8> = Vec::with_capacity(self.store.len() + self.base.table(b"glyf").len() + 64);
        let mut loca: Vec<u8> = Vec::with_capacity(count * 4 + 4);
        let mut all: Option<[i16; 4]> = None;
        let (mut left, mut right, mut far, mut widest) = (i16::MAX, i16::MAX, i16::MIN, 0u16);
        for g in &self.glyphs {
            loca.p32(glyf.len() as u32);
            let at = glyf.len();
            match g.body {
                Body::New(a, l) => glyf.extend_from_slice(&self.store[a as usize..(a + l) as usize]),
                Body::Old(o) => {
                    let d = self.base.raw(o as usize);
                    if d.len() >= 10 {
                        glyf.extend_from_slice(d.0);
                        if d.i16(0) < 0 && !self.moved.is_empty() {
                            for p in parts(d).unwrap_or_default() {
                                if let Some(k) = self.moved.get(&p.glyph) {
                                    glyf[at + p.at..at + p.at + 2].copy_from_slice(&k.to_be_bytes());
                                }
                            }
                        }
                        while glyf.len() % 4 != 0 {
                            glyf.push(0);
                        }
                    }
                }
            }
            widest = widest.max(g.adv);
            let d = Data(&glyf).at(at);
            if d.len() >= 10 {
                let b = [d.i16(2), d.i16(4), d.i16(6), d.i16(8)];
                let k = all.get_or_insert(b);
                *k = [k[0].min(b[0]), k[1].min(b[1]), k[2].max(b[2]), k[3].max(b[3])];
                let wide = b[2] as i32 - b[0] as i32;
                left = left.min(g.lsb);
                right = right.min((g.adv as i32 - g.lsb as i32 - wide).clamp(-32768, 32767) as i16);
                far = far.max((g.lsb as i32 + wide).clamp(-32768, 32767) as i16);
            }
        }
        loca.p32(glyf.len() as u32);
        if glyf.is_empty() {
            glyf.p32(0);
        }
        let all = all.unwrap_or([0; 4]);
        // Widths: the last ones that are equal are written once.
        let mut long = count;
        while long > 1 && self.glyphs[long - 1].adv == self.glyphs[long - 2].adv {
            long -= 1;
        }
        let mut hmtx = Vec::with_capacity(count * 4);
        for (i, g) in self.glyphs.iter().enumerate() {
            if i < long { hmtx.p16(g.adv); }
            hmtx.pi(g.lsb);
        }
        let b = self.base;
        let round = |x: f32| crate::num::unit(x);
        let (top, bottom, cell) = (round(m.top), round(m.bottom), round(m.cell));

        let mut head = b.table(b"head").0[..54].to_vec();
        head[..8].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
        head[8..12].fill(0);
        head[12..16].copy_from_slice(&0x5F0F3CF5u32.to_be_bytes());
        if !self.hints {
            // Without hints nothing but "the line is at 0" is true.
            head[16..18].copy_from_slice(&3u16.to_be_bytes());
            head[46..48].copy_from_slice(&6u16.to_be_bytes());
        } else {
            let f = u16::from_be_bytes([head[16], head[17]]) & 0x181F;
            head[16..18].copy_from_slice(&f.to_be_bytes());
        }
        for (i, v) in all.iter().enumerate() {
            head[36 + i * 2..38 + i * 2].copy_from_slice(&v.to_be_bytes());
        }
        head[18..20].copy_from_slice(&(m.em as u16).to_be_bytes());
        head[44..46].copy_from_slice(&(n.bold as u16 | (n.italic as u16) << 1).to_be_bytes());
        head[48..54].copy_from_slice(&[0, 2, 0, 1, 0, 0]);

        let mut hhea = Vec::new();
        hhea.p32(0x10000);
        for v in [top, bottom, 0] { hhea.pi(v); }
        hhea.p16(widest);
        let none = left == i16::MAX;
        for v in if none { [0, 0, 0] } else { [left, right, far] } { hhea.pi(v); }
        // The slope of the text cursor
        for v in if m.slant == 0.0 { [1, 0, 0] } else { [1000, round(m.slant * 1000.0), 0] } { hhea.pi(v); }
        for _ in 0..5 { hhea.p16(0); }
        hhea.p16(long as u16);

        let mut maxp = b.table(b"maxp").0.to_vec();
        if maxp.len() < 32 || !self.hints {
            maxp = vec![0; 32];
            maxp[1] = 1;
            for (o, v) in [(14, 2u16), (20, 0), (24, 64)] { maxp[o..o + 2].copy_from_slice(&v.to_be_bytes()); }
        }
        maxp.truncate(32);
        // Browsers refuse the whole font for a wrong number of zones.
        if !(1..=2).contains(&u16::from_be_bytes([maxp[14], maxp[15]])) { maxp[14..16].copy_from_slice(&[0, 2]); }
        maxp[..4].copy_from_slice(&0x10000u32.to_be_bytes());
        maxp[4..6].copy_from_slice(&(count as u16).to_be_bytes());
        for (o, v) in [(6, self.most.0), (8, self.most.1)] {
            let old = u16::from_be_bytes([maxp[o], maxp[o + 1]]);
            maxp[o..o + 2].copy_from_slice(&old.max(v).to_be_bytes());
        }

        let mut t: BTreeMap<Tag, Vec<u8>> = BTreeMap::new();
        t.insert(*b"OS/2", self.os2(n, m, top, bottom, cell));
        let mut post = Vec::new();
        post.p32(0x30000);
        let angle = if m.slant == 0.0 { 0.0 } else { -degrees(m.slant) };
        post.p32((angle * 65536.0) as i32 as u32);
        let old = b.table(b"post");
        let (up, ut) = if old.len() >= 32 && old.i16(10) > 0 { (round(old.i16(8) as f32 * m.size), round(old.i16(10) as f32 * m.size).max(1)) } else { (round(-0.1 * m.em), round(0.05 * m.em)) };
        post.pi(up);
        post.pi(ut);
        post.p32(1);
        for _ in 0..4 { post.p32(0); }
        t.insert(*b"post", post);
        t.insert(*b"name", names(n));
        t.insert(*b"cmap", characters(&self.cmap)?);
        for (k, v) in [(b"glyf", glyf), (b"loca", loca), (b"hmtx", hmtx), (b"head", head), (b"hhea", hhea), (b"maxp", maxp)] {
            t.insert(*k, v);
        }
        if self.hints {
            let g = b.table(b"gasp");
            let n = g.u16(2) as usize;
            let good = g.u16(0) < 2 && n > 0 && g.len() >= 4 + n * 4 && g.u16(n * 4) == 0xFFFF && (1..n).all(|i| g.u16(i * 4) < g.u16(4 + i * 4)) && (0..n).all(|i| g.u16(6 + i * 4) < if g.u16(0) == 0 { 4 } else { 16 });
            for k in [b"cvt ", b"fpgm", b"prep", b"gasp"] {
                if !b.table(k).is_empty() && (k != b"gasp" || good) && (k != b"cvt " || b.table(k).len() % 2 == 0) {
                    t.insert(*k, b.table(k).0.to_vec());
                }
            }
        }
        if !t.contains_key(b"gasp") {
            // Smooth at every size
            t.insert(*b"gasp", vec![0, 1, 0, 1, 0xFF, 0xFF, 0, 0x0F]);
            if !self.hints {
                // The usual small program that only fills gaps in very small sizes
                t.insert(*b"prep", vec![0xB8, 0x01, 0xFF, 0x85, 0xB0, 0x04, 0x8D]);
            }
        }
        for (k, l) in [(b"GSUB", swap), (b"GPOS", place)] {
            if let Some(l) = l.filter(|l| !l.is_empty() && l.count() > 0) {
                t.insert(*k, l.write().ok_or(Fault { code: "too_many_rules", what: String::from_utf8_lossy(k).into() })?);
            }
        }
        if t.contains_key(b"GSUB") || t.contains_key(b"GPOS") {
            t.insert(*b"GDEF", kinds.write());
        }
        Ok(file(&t))
    }
    fn os2(&self, n: &Names, m: &Measures, top: i16, bottom: i16, cell: i16) -> Vec<u8> {
        let b = self.base;
        let old = b.table(b"OS/2");
        let known = old.len() >= 78;
        let pick = |o: usize, or: f32| if known { crate::num::unit(old.i16(o) as f32 * m.size) } else { crate::num::unit(or * m.em) };
        let mut o = Vec::new();
        o.p16(4);
        o.pi(cell);
        o.p16(if n.bold { 700 } else { 400 });
        o.p16(if known { old.u16(6).clamp(1, 9) } else { 5 });
        o.p16(m.embedding);
        // Small letters below and above the line, the line through a word
        for (i, v) in [0.65, 0.6, 0.0, 0.075, 0.65, 0.6, 0.0, 0.35, 0.05, 0.3].iter().enumerate() {
            o.pi(pick(10 + i * 2, *v));
        }
        o.pi(0);
        // The old description by ten numbers: Latin text, all signs equally wide
        let p = |i: usize| if known { old.u8(32 + i) } else { 0 };
        o.extend([2, p(1), if n.bold { 8 } else { 5 }, 9, p(4), p(5), p(6), if n.italic { 9 } else { p(7).min(8) }, p(8), p(9)]);
        let has = |a: u32, z: u32| self.cmap.range(a..=z).next().is_some();
        let mut r = [0u32; 4];
        for (bit, a, z) in RANGES {
            if has(*a, *z) { r[*bit as usize / 32] |= 1 << (bit % 32); }
        }
        r.iter().for_each(|v| o.p32(*v));
        o.extend(b"NONE");
        o.p16(0x80 | if n.italic { 1 } else { 0 } | if n.bold { 0x20 } else { 0 } | if !n.bold && !n.italic { 0x40 } else { 0 });
        o.p16(self.cmap.keys().next().map_or(0, |c| (*c).min(0xFFFF)) as u16);
        o.p16(self.cmap.keys().next_back().map_or(0, |c| (*c).min(0xFFFF)) as u16);
        for v in [top, bottom, 0] { o.pi(v); }
        o.p16(top.max(0) as u16);
        o.p16((-(bottom as i32)).max(0) as u16);
        // The old character sets of Windows
        let mut cp = 1u32;
        for (bit, c) in [(1, 0x10D), (2, 0x436), (3, 0x3C9), (4, 0x131), (5, 0x5D0), (6, 0x628), (7, 0x101), (8, 0x1B0), (16, 0xE01), (17, 0x3042), (18, 0x7684), (19, 0xAC00), (20, 0x9AD4)] {
            if self.cmap.contains_key(&c) { cp |= 1 << bit; }
        }
        o.p32(cp);
        o.p32(0);
        let top_of = |c| b.top(c).map_or(0, crate::num::unit);
        o.pi(top_of('x'));
        o.pi(top_of('H'));
        for v in [0u16, 32, 3] { o.p16(v); }
        o
    }
}
/// The angle of a slope, in degrees: good to a hundredth for the slopes of letters.
fn degrees(t: f32) -> f32 {
    let t2 = t * t;
    (t - t * t2 / 3.0 + t * t2 * t2 / 5.0) * 57.29578
}
const RANGES: &[(u8, u32, u32)] = &[(0, 0x41, 0x7E), (1, 0xA1, 0xFF), (2, 0x100, 0x17F), (3, 0x180, 0x24F), (4, 0x250, 0x2AF), (5, 0x2B0, 0x2FF), (6, 0x300, 0x36F), (7, 0x370, 0x3FF), (9, 0x400, 0x4FF), (10, 0x531, 0x58F), (11, 0x591, 0x5FF), (13, 0x600, 0x6FF),
    (13, 0x750, 0x77F), (24, 0xE00, 0xE7F), (29, 0x1E00, 0x1EFF), (30, 0x1F00, 0x1FFF), (31, 0x2010, 0x206F), (32, 0x2070, 0x209F), (33, 0x20A0, 0x20CF), (35, 0x2100, 0x214F), (36, 0x2150, 0x218F), (37, 0x2190, 0x21FF), (38, 0x2200, 0x22FF), (39, 0x2300, 0x23FF),
    (43, 0x2500, 0x257F), (44, 0x2580, 0x259F), (45, 0x25A0, 0x25FF), (46, 0x2600, 0x26FF), (47, 0x2700, 0x27BF), (48, 0x3000, 0x303F), (49, 0x3040, 0x309F), (50, 0x30A0, 0x30FF), (56, 0xAC00, 0xD7AF), (57, 0x10000, 0x10FFFF), (59, 0x4E00, 0x9FFF), (60, 0xE000, 0xF8FF),
    (63, 0xFB50, 0xFDFF), (67, 0xFE70, 0xFEFE), (68, 0xFF00, 0xFFEF), (82, 0x2800, 0x28FF)];

fn names(n: &Names) -> Vec<u8> {
    let style = n.style();
    let full = if style == "Regular" { n.family.clone() } else { alloc::format!("{} {style}", n.family) };
    let mut v: Vec<(u16, u16, String)> = vec![
        (0x409, 0, n.copyright.clone()), (0x409, 1, n.family.clone()), (0x409, 2, style.into()), (0x409, 3, alloc::format!("{};{}", n.version, n.file())), (0x409, 4, full),
        (0x409, 5, alloc::format!("Version {}", n.version)), (0x409, 6, n.file()), (0x409, 7, n.trademark.clone()), (0x409, 10, n.about.clone()), (0x409, 13, n.licence.clone()), (0x409, 14, n.address.clone()),
    ];
    if !n.arabic.is_empty() {
        let s = ["عادي", "عريض", "مائل", "عريض مائل"][n.bold as usize + n.italic as usize * 2];
        v.extend([(0x401, 1, n.arabic.clone()), (0x401, 2, s.into()), (0x401, 4, if style == "Regular" { n.arabic.clone() } else { alloc::format!("{} {s}", n.arabic) })]);
    }
    v.retain(|x| !x.2.is_empty());
    v.sort_by_key(|x| (x.0, x.1));
    let (mut o, mut text) = (Vec::new(), Vec::new());
    o.p16(0);
    o.p16(v.len() as u16);
    o.p16(6 + v.len() as u16 * 12);
    for (lang, id, s) in v {
        let at = text.len();
        // The whole table holds 64 KB. What is longer stands in full in the files beside the font, and the font says so.
        let most = match id { 0 => 12000, 13 => 10000, _ => 2500 };
        let long = s.encode_utf16().count() > most;
        s.encode_utf16().take(if long { most - 40 } else { most }).for_each(|c| text.p16(c));
        if long { " … (all of it: see the files beside the font)".encode_utf16().take(40).for_each(|c| text.p16(c)); }
        for x in [3, 1, lang, id, (text.len() - at) as u16, at as u16] { o.p16(x); }
    }
    o.extend(text);
    o
}
fn characters(m: &BTreeMap<u32, u16>) -> Result<Vec<u8>, Fault> {
    let runs = |max: u32| {
        let mut v: Vec<(u32, u32, u32)> = vec![];
        for (&c, &g) in m.range(..=max) {
            match v.last_mut() {
                Some(l) if l.1 + 1 == c && l.2 + (c - l.0) == g as u32 => l.1 = c,
                _ => v.push((c, c, g as u32)),
            }
        }
        v
    };
    let all = runs(0x10FFFF);
    let mut low = runs(0xFFFE);
    // The old format holds about 8,000 pieces. Programs of today read the new one, which has everything.
    low.truncate(8000);
    low.push((0xFFFF, 0xFFFF, 0));
    let n = low.len() as u16;
    let lg = n.ilog2() as u16;
    let two = 2u16 << lg;
    let mut f = Vec::new();
    for v in [4, 16 + n * 8, 0, n * 2, two, lg, n * 2 - two] { f.p16(v); }
    low.iter().for_each(|g| f.p16(g.1 as u16));
    f.p16(0);
    low.iter().for_each(|g| f.p16(g.0 as u16));
    low.iter().for_each(|g| f.p16((g.2 as u16).wrapping_sub(g.0 as u16)));
    low.iter().for_each(|_| f.p16(0));
    let mut o = Vec::new();
    o.p16(0);
    o.p16(4);
    let (a, b) = (36u32, 36 + f.len() as u32);
    for (p, e, at) in [(0u16, 3u16, a), (0, 4, b), (3, 1, a), (3, 10, b)] {
        o.p16(p);
        o.p16(e);
        o.p32(at);
    }
    o.extend(f);
    o.p16(12);
    o.p16(0);
    o.p32(16 + all.len() as u32 * 12);
    o.p32(0);
    o.p32(all.len() as u32);
    for g in all {
        o.p32(g.0);
        o.p32(g.1);
        o.p32(g.2);
    }
    Ok(o)
}
fn sum(d: &[u8]) -> u32 {
    let mut s = 0u32;
    let mut c = d.chunks_exact(4);
    for w in &mut c {
        s = s.wrapping_add(u32::from_be_bytes([w[0], w[1], w[2], w[3]]));
    }
    let r = c.remainder();
    if !r.is_empty() {
        let mut w = [0; 4];
        w[..r.len()].copy_from_slice(r);
        s = s.wrapping_add(u32::from_be_bytes(w));
    }
    s
}
fn file(t: &BTreeMap<Tag, Vec<u8>>) -> Vec<u8> {
    let n = t.len() as u16;
    let lg = n.ilog2() as u16;
    let mut o = Vec::with_capacity(t.values().map(|v| v.len() + 20).sum::<usize>() + 12);
    o.p32(0x10000);
    for v in [n, 16 << lg, lg, n * 16 - (16 << lg)] { o.p16(v); }
    let (mut at, mut head) = (12 + n as usize * 16, 0);
    for (k, v) in t {
        o.extend(k);
        for x in [sum(v), at as u32, v.len() as u32] { o.p32(x); }
        if k == b"head" { head = at; }
        at += v.len().div_ceil(4) * 4;
    }
    for v in t.values() {
        o.extend(v);
        while o.len() % 4 != 0 { o.push(0); }
    }
    let fix = 0xB1B0_AFBAu32.wrapping_sub(sum(&o));
    o[head + 8..head + 12].copy_from_slice(&fix.to_be_bytes());
    o
}
