//! One font file (or one font out of a collection): its tables, characters, widths, names and shapes.
use crate::cff::Cff;
use crate::outline::{Move, Outline, Pt};
use crate::read::{fault, Data, Fault, Tag};
use crate::var::Var;
use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

#[derive(Clone)]
pub struct Font {
    data: Arc<Vec<u8>>,
    pub tables: BTreeMap<Tag, (usize, usize)>,
    pub upem: f32,
    /// How many glyphs.
    pub n: usize,
    pub cmap: Arc<BTreeMap<u32, u16>>,
    wide: usize,
    long: bool,
    cff: Option<Arc<Cff>>,
    pub var: Option<Var>,
    /// The size of the file.
    pub bytes: usize,
}

/// How many fonts a file holds. 1 for everything that is not a collection.
pub fn count(data: &[u8]) -> usize {
    let d = Data(data);
    if d.tag(0) == *b"ttcf" { d.u32(8).clamp(1, 256) as usize } else { 1 }
}

impl Font {
    pub fn open(data: Arc<Vec<u8>>, index: usize) -> Result<Font, Fault> {
        let d = Data(&data);
        let mut b = 0;
        if d.tag(0) == *b"ttcf" {
            if index >= count(&data) {
                return fault("no_such_font", index);
            }
            b = d.u32(12 + index * 4) as usize;
        }
        match &d.tag(b) {
            [0, 1, 0, 0] | b"true" | b"OTTO" => {}
            b"wOFF" => return fault("web_font", "WOFF"),
            b"wOF2" => return fault("web_font", "WOFF2"),
            _ => return fault("not_a_font", ""),
        }
        let mut tables = BTreeMap::new();
        for i in 0..d.u16(b + 4) as usize {
            let r = b + 12 + i * 16;
            let (o, l) = (d.u32(r + 8) as usize, d.u32(r + 12) as usize);
            if l > 0 && d.has(o, l) {
                tables.insert(d.tag(r), (o, l));
            }
        }
        let t = |k: &Tag| tables.get(k).map_or(Data(&[]), |&(o, l)| d.part(o, l));
        for (k, least) in [(b"head", 54), (b"hhea", 36), (b"maxp", 6), (b"hmtx", 4), (b"cmap", 4)] {
            if t(k).len() < least {
                return fault("damaged", String::from_utf8_lossy(k));
            }
        }
        let (upem, n, wide) = (t(b"head").u16(18), t(b"maxp").u16(4) as usize, t(b"hhea").u16(34) as usize);
        if !(16..=16384).contains(&upem) || n == 0 {
            return fault("damaged", "head");
        }
        if wide == 0 || wide > n || t(b"hmtx").len() < wide * 4 {
            return fault("damaged", "hmtx");
        }
        let long = t(b"head").u16(50) != 0;
        let mut cff = None;
        if tables.contains_key(b"glyf") && tables.contains_key(b"loca") {
            if t(b"loca").len() < (n + 1) * if long { 4 } else { 2 } {
                return fault("damaged", "loca");
            }
        } else if tables.contains_key(b"CFF ") {
            let c = Cff::open(t(b"CFF "))?;
            if c.count() < n {
                return fault("damaged", "CFF");
            }
            cff = Some(Arc::new(c));
        } else {
            return fault("unsupported", if tables.contains_key(b"CFF2") { "CFF2" } else { "no outlines" });
        }
        let cmap = characters(t(b"cmap"), n);
        if cmap.is_empty() {
            return fault("damaged", "cmap");
        }
        let var = if cff.is_none() && tables.contains_key(b"gvar") { Var::open(t(b"fvar")) } else { None };
        let bytes = data.len();
        Ok(Font { upem: upem as f32, n, cmap: Arc::new(cmap), wide, long, cff, var, tables, data, bytes })
    }
    pub fn table(&self, k: &Tag) -> Data<'_> {
        self.tables.get(k).map_or(Data(&[]), |&(o, l)| Data(&self.data).part(o, l))
    }
    pub fn is_cff(&self) -> bool {
        self.cff.is_some()
    }
    /// The same file at another weight.
    pub fn at(&self, user: &[f32]) -> Font {
        let mut f = self.clone();
        let mut v = f.var.take();
        if let Some(v) = &mut v {
            v.place(user, self.table(b"avar"));
        }
        f.var = v;
        f
    }
    /// The file at this weight, all other axes as drawn. `None`: it has no axis for the weight.
    pub fn at_weight(&self, w: f32) -> Option<Font> {
        let v = self.var.as_ref()?;
        v.axes.iter().find(|a| &a.tag == b"wght")?;
        let user: Vec<f32> = v.axes.iter().map(|a| if &a.tag == b"wght" { w } else { a.def }).collect();
        Some(self.at(&user))
    }
    fn varies(&self) -> Option<&Var> {
        self.var.as_ref().filter(|v| !v.is_default())
    }
    pub fn is_moved(&self) -> bool {
        self.varies().is_some()
    }
    pub fn glyph(&self, c: u32) -> Option<u16> {
        self.cmap.get(&c).copied()
    }
    pub fn plain_adv(&self, g: usize) -> f32 {
        self.table(b"hmtx").u16(g.min(self.wide - 1) * 4) as f32
    }
    pub fn plain_lsb(&self, g: usize) -> i16 {
        let h = self.table(b"hmtx");
        if g < self.wide { h.i16(g * 4 + 2) } else { h.i16(self.wide * 4 + (g - self.wide) * 2) }
    }
    pub fn adv(&self, g: usize) -> f32 {
        match self.varies() {
            None => self.plain_adv(g),
            Some(_) => self.full(g).map_or(self.plain_adv(g), |x| x.1),
        }
    }
    /// The bytes of a glyph in the table `glyf`.
    pub fn raw(&self, g: usize) -> Data<'_> {
        let l = self.table(b"loca");
        let o = |i: usize| if self.long { l.u32(i * 4) as usize } else { l.u16(i * 2) as usize * 2 };
        if g >= self.n || self.cff.is_some() {
            return Data(&[]);
        }
        let (a, b) = (o(g), o(g + 1));
        if b <= a { Data(&[]) } else { self.table(b"glyf").part(a, b - a) }
    }
    /// The shape of a glyph. An empty one for a space. `None`: damaged.
    pub fn outline(&self, g: usize) -> Option<Outline> {
        self.full(g).map(|x| x.0)
    }
    /// The shape and the width.
    pub fn full(&self, g: usize) -> Option<(Outline, f32)> {
        if g >= self.n {
            return None;
        }
        if let Some(c) = &self.cff {
            let mut o = c.outline(self.table(b"CFF "), g, self.upem * 0.0004 / c.scale.max(0.001))?;
            // A font matrix of its own, for example 1/2048 for 2048 units.
            let s = c.scale * self.upem / 1000.0;
            if (s - 1.0).abs() > 0.001 {
                o = o.moved(Move::size(s));
            }
            return Some((o, self.plain_adv(g)));
        }
        let mut budget = 300;
        self.simple_or_made(g, 0, &mut budget)
    }
    /// The points of a glyph as they stand in the file, before the left edge moves them.
    pub fn as_written(&self, g: usize) -> Option<Outline> {
        let mut budget = 300;
        self.simple_or_made(g, 1, &mut budget).map(|x| x.0)
    }
    fn simple_or_made(&self, g: usize, depth: u8, budget: &mut u32) -> Option<(Outline, f32)> {
        if g >= self.n || depth > 8 || *budget == 0 {
            return None;
        }
        *budget -= 1;
        let (d, adv) = (self.raw(g), self.plain_adv(g));
        let nc = d.i16(0);
        let edge = |x: f32| Pt { x, y: 0.0, on: true };
        if d.len() < 10 || nc >= 0 {
            let mut o = if d.len() < 10 { Outline::default() } else { Outline::decode(d)? };
            let mut w = adv;
            // The table of widths says where the left edge belongs; every program moves the glyph there.
            let left = if d.len() < 10 || depth > 0 { 0.0 } else { d.i16(2) as f32 - self.plain_lsb(g) as f32 };
            if self.varies().is_none() && left != 0.0 {
                o.p.iter_mut().for_each(|q| q.x -= left);
            }
            if let Some(v) = self.varies() {
                let mut p = o.p.clone();
                p.extend([edge(left), edge(left + adv), edge(0.0), edge(0.0)]);
                let t = v.deltas(self.table(b"gvar"), g, &p, &o.ends)?;
                let n = o.p.len();
                let begin = left + t[n].0;
                let shift = if depth > 0 { 0.0 } else { begin };
                for (q, m) in o.p.iter_mut().zip(&t) {
                    q.x += m.0 - shift;
                    q.y += m.1;
                }
                w = crate::num::round(adv + t[n + 1].0 - t[n].0);
            }
            return Some((o, w));
        }
        let parts = parts(d)?;
        let mut places: Vec<Pt> = parts.iter().map(|p| if p.flags & 2 != 0 { Pt { x: p.a as f32, y: p.b as f32, on: true } } else { edge(0.0) }).collect();
        let mut w = adv;
        // For a glyph made of parts programs do not agree about the left edge; the drawn places count, as in CoreText.
        let mut shift = 0.0;
        if let Some(v) = self.varies() {
            let n = places.len();
            places.extend([edge(0.0), edge(adv), edge(0.0), edge(0.0)]);
            let t = v.deltas(self.table(b"gvar"), g, &places, &[])?;
            for (q, m) in places.iter_mut().zip(&t) {
                q.x += m.0;
                q.y += m.1;
            }
            if depth == 0 { shift += t[n].0; }
            w = crate::num::round(adv + t[n + 1].0 - t[n].0);
        }
        let mut out = Outline::default();
        for (p, at) in parts.iter().zip(&places) {
            let (s, _) = self.simple_or_made(p.glyph as usize, depth + 1, budget)?;
            let [a, b, c, e] = p.turn;
            let mut q: Vec<(f32, f32)> = s.p.iter().map(|q| (a * q.x + c * q.y, b * q.x + e * q.y)).collect();
            let (dx, dy) = if p.flags & 2 != 0 {
                if p.flags & 0x800 != 0 { (at.x * crate::num::hypot(a, b), at.y * crate::num::hypot(c, e)) } else { (at.x, at.y) }
            } else {
                let (h, k) = (out.p.get(p.a as u16 as usize)?, q.get(p.b as u16 as usize)?);
                (h.x - k.0, h.y - k.1)
            };
            for r in &mut q {
                r.0 += dx;
                r.1 += dy;
            }
            let mut m = s;
            m.p.iter_mut().zip(&q).for_each(|(o, r)| { o.x = r.0; o.y = r.1 });
            if out.p.len() + m.p.len() > 30000 {
                return None;
            }
            out.add(&m);
        }
        if shift != 0.0 {
            out.p.iter_mut().for_each(|q| q.x -= shift);
        }
        Some((out, w))
    }
    /// The width of the cell, when all letters and signs of ASCII have the same. A slip of rounding (up to 0.3 % of the cell) does not count: the width of most signs wins.
    pub fn cell(&self) -> Option<f32> {
        let mut all: Vec<(f32, usize)> = Vec::new();
        for c in 0x21..0x7F {
            let a = self.adv(self.glyph(c)? as usize);
            match all.iter().position(|x| x.0 == a) { Some(i) => all[i].1 += 1, None if all.len() < 4 => all.push((a, 1)), None => return None }
        }
        let w = all.iter().max_by_key(|x| x.1)?.0;
        (w > 0.0 && all.iter().all(|x| (x.0 - w).abs() <= (w * 0.003).max(1.0))).then_some(w)
    }
    /// The upper edge of a letter, for the sizes of capitals and small letters.
    pub fn top(&self, c: char) -> Option<f32> {
        Some(self.outline(self.glyph(c as u32)? as usize)?.bounds()?.y1)
    }
    pub fn bold(&self) -> bool {
        if let Some(v) = &self.var {
            if let Some(i) = v.axes.iter().position(|a| &a.tag == b"wght") {
                return v.user[i] >= 600.0;
            }
        }
        self.weight() >= 600
    }
    pub fn weight(&self) -> u16 {
        if let Some(v) = &self.var {
            if let Some(i) = v.axes.iter().position(|a| &a.tag == b"wght") {
                return v.user[i] as u16;
            }
        }
        // The number is often wrong: missing, counted from 1 to 9, 400 in every style, or 558 in the bold of a well known family. What the font calls itself counts more.
        let w = match self.table(b"OS/2").u16(4) { 0 => 400, w @ 1..=9 => w * 100, w => w };
        let says = self.table(b"head").u16(44) & 1 != 0 || self.table(b"OS/2").u16(62) & 0x20 != 0 || w == 400 && self.style_says(&["bold"]);
        if says && w < 600 { 700 } else { w }
    }
    pub fn italic(&self) -> bool {
        self.table(b"head").u16(44) & 2 != 0 || self.table(b"OS/2").u16(62) & 1 != 0 || self.style_says(&["italic", "oblique"])
    }
    /// Is one of these words in the name of the style, as a whole word?
    fn style_says(&self, words: &[&str]) -> bool {
        self.style().split(|c: char| !c.is_alphanumeric()).any(|w| words.iter().any(|x| w.eq_ignore_ascii_case(x)))
    }
    pub fn name(&self, id: u16) -> Option<String> {
        self.names(id).into_iter().next()
    }
    /// Every text that the font has for this name, the best one first: other languages and other systems can say something else.
    pub fn names(&self, id: u16) -> Vec<String> {
        let d = self.table(b"name");
        let at = d.u16(4) as usize;
        let mut all: Vec<(u8, String)> = Vec::new();
        for i in 0..d.u16(2) as usize {
            let r = 6 + i * 12;
            if d.u16(r + 6) != id {
                continue;
            }
            let (p, lang, s) = (d.u16(r), d.u16(r + 4), d.part(at + d.u16(r + 10) as usize, d.u16(r + 8) as usize));
            let rank = match (p, lang) { (3, 0x409) => 0, (0, _) => 1, (1, 0) => 2, (3, _) => 3, _ => 4 };
            let text = if p == 1 {
                s.0.iter().map(|b| mac(*b)).collect()
            } else {
                char::decode_utf16((0..s.len() / 2).map(|i| s.u16(i * 2))).map(|c| c.unwrap_or('?')).collect::<String>()
            };
            let text = text.trim();
            if !text.is_empty() && all.len() < 200 { all.push((rank, text.into())); }
        }
        all.sort_by_key(|x| x.0);
        let mut out: Vec<String> = Vec::new();
        all.into_iter().for_each(|x| if !out.contains(&x.1) { out.push(x.1) });
        out
    }
    /// What the owner says inside the table of the outlines. Old OTF fonts often say it only there.
    pub fn notice(&self) -> String {
        self.cff.as_ref().map_or(String::new(), |c| c.said(self.table(b"CFF ")).trim().into())
    }
    pub fn family(&self) -> String {
        self.name(16).or_else(|| self.name(1)).unwrap_or_default()
    }
    pub fn style(&self) -> String {
        self.name(17).or_else(|| self.name(2)).unwrap_or_default()
    }
}

pub struct Part {
    pub flags: u16,
    pub glyph: u16,
    pub a: i16,
    pub b: i16,
    pub turn: [f32; 4],
    /// Where the number of the glyph stands, to change it.
    pub at: usize,
}
/// The parts of a glyph that is made of others.
pub fn parts(d: Data) -> Option<Vec<Part>> {
    let (mut v, mut p) = (Vec::new(), 10);
    loop {
        if !d.has(p, 6) || v.len() > 255 {
            return None;
        }
        let (flags, glyph, at) = (d.u16(p), d.u16(p + 2), p + 2);
        p += 4;
        let (a, b) = match (flags & 1 != 0, flags & 2 != 0) {
            (true, _) => { p += 4; (d.i16(p - 4), d.i16(p - 2)) }
            (false, true) => { p += 2; (d.u8(p - 2) as i8 as i16, d.u8(p - 1) as i8 as i16) }
            (false, false) => { p += 2; (d.u8(p - 2) as i16, d.u8(p - 1) as i16) }
        };
        let mut turn = [1.0, 0.0, 0.0, 1.0];
        if flags & 8 != 0 {
            turn = [d.f2(p), 0.0, 0.0, d.f2(p)];
            p += 2;
        } else if flags & 0x40 != 0 {
            turn = [d.f2(p), 0.0, 0.0, d.f2(p + 2)];
            p += 4;
        } else if flags & 0x80 != 0 {
            turn = [d.f2(p), d.f2(p + 2), d.f2(p + 4), d.f2(p + 6)];
            p += 8;
        }
        if p > d.len() {
            return None;
        }
        v.push(Part { flags, glyph, a, b, turn, at });
        if flags & 0x20 == 0 {
            return Some(v);
        }
    }
}

/// The signs 128 to 255 of the old Mac.
const MAC: &str = "ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü†°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø¿¡¬√ƒ≈∆«»…\u{A0}ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{F8FF}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛ˇ";
pub fn mac(b: u8) -> char {
    if b < 128 { b as char } else { MAC.chars().nth(b as usize - 128).unwrap_or('?') }
}
fn characters(c: Data, n: usize) -> BTreeMap<u32, u16> {
    let mut m = BTreeMap::new();
    let rank = |i: usize| match (c.u16(4 + i * 8), c.u16(6 + i * 8)) { (3, 10) => 0, (0, 4 | 6) => 1, (3, 1) => 2, (0, 0..=3) => 3, (3, 0) => 4, _ => 9 };
    let mut order: Vec<usize> = (0..(c.u16(2) as usize).min(64)).filter(|i| rank(*i) < 9).collect();
    order.sort_by_key(|i| rank(*i));
    let mut done: Vec<usize> = Vec::new();
    for i in order {
        let s = c.u32(8 + i * 8) as usize;
        if done.contains(&s) {
            continue;
        }
        done.push(s);
        let mut put = |ch: u32, g: u32| if g != 0 && (g as usize) < n && ch < 0x110000 && !(0xD800..0xE000).contains(&ch) { m.entry(ch).or_insert(g as u16); };
        let d = c.at(s);
        match d.u16(0) {
            4 => {
                let sc = (d.u16(6) / 2) as usize;
                for k in 0..sc {
                    let (e, st, del, at) = (d.u16(14 + k * 2), d.u16(16 + (sc + k) * 2), d.u16(16 + (sc * 2 + k) * 2), 16 + (sc * 3 + k) * 2);
                    let r = d.u16(at) as usize;
                    if !d.has(at, 2) || st > e {
                        continue;
                    }
                    for ch in st..=e {
                        if ch == 0xFFFF {
                            break;
                        }
                        let g = if r == 0 { ch.wrapping_add(del) } else { match d.u16(at + r + (ch - st) as usize * 2) { 0 => 0, g => g.wrapping_add(del) } };
                        put(ch as u32, g as u32);
                    }
                }
            }
            6 => (0..d.u16(8) as u32).for_each(|k| put(d.u16(6) as u32 + k, d.u16(10 + k as usize * 2) as u32)),
            12 => {
                let groups = (d.u32(12) as usize).min(d.len() / 12);
                for k in 0..groups {
                    let r = 16 + k * 12;
                    let (a, b, g) = (d.u32(r), d.u32(r + 4).min(0x10FFFF), d.u32(r + 8));
                    if g as usize >= n || a > b {
                        continue;
                    }
                    for ch in a..=b.min(a.saturating_add(n as u32 - g)) {
                        put(ch, g + (ch - a));
                    }
                }
            }
            _ => {}
        }
    }
    // A font from before 2000 can know its characters only by the numbers of the old Mac.
    if m.is_empty() {
        for i in (0..(c.u16(2) as usize).min(64)).filter(|i| (c.u16(4 + i * 8), c.u16(6 + i * 8)) == (1, 0)) {
            let d = c.at(c.u32(8 + i * 8) as usize);
            for b in 32..=255u8 {
                let g = match d.u16(0) { 0 => d.u8(6 + b as usize) as u16, 6 => (b as u16).checked_sub(d.u16(6)).filter(|k| *k < d.u16(8)).map_or(0, |k| d.u16(10 + k as usize * 2)), _ => 0 };
                if g != 0 && (g as usize) < n && b != 127 { m.entry(mac(b) as u32).or_insert(g); }
            }
        }
    }
    m
}
