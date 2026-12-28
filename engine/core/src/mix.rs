//! One style of the new family: letters from one font, everything else from others.
use crate::arabic::{self, Plan, Wide};
use crate::draw;
use crate::font::{parts, Font};
use crate::icons;
use crate::joined;
use crate::json::q;
use crate::layout::{Kinds, Layout, Lookup, NewLayout, Sub};
use crate::num::round;
use crate::outline::{Bounds, Move, Outline};
use crate::place::{Cell, Fit, Rule};
use crate::read::{fault, Fault, Tag};
use crate::shape::{self, Rules, GENERAL};
use crate::write::{Body, Build, Glyph, Measures, Names};
use alloc::{collections::{BTreeMap, BTreeSet}, format, string::String, vec, vec::Vec};

/// The slope of an italic that the engine makes itself.
pub const SLANT: f32 = 0.18;

pub enum How {
    Rule(Rule),
    Icons(icons::Kind),
}
pub struct Extra<'a> {
    pub font: &'a Font,
    /// The same for the first style: it decides how many cells a sign gets.
    pub first: &'a Font,
    pub fake_bold: bool,
    pub fake_italic: bool,
    pub chars: Vec<(u32, u32)>,
    pub how: How,
    /// Does it replace signs that the letters already have?
    pub wins: bool,
}
pub struct Joined<'a> {
    pub font: &'a Font,
    pub rules: &'a Rules,
    /// Also take the single signs (= > !), so that they fit to the joined ones.
    pub signs: bool,
    pub more: Vec<Tag>,
    pub without: Vec<String>,
}
pub struct Arabic<'a> {
    pub plan: &'a Plan,
    /// The size and the letters with two cells: decided once, for the first style. All styles must have the same widths.
    pub size: f32,
    pub two: BTreeSet<(u32, u8)>,
    pub up: f32,
}
/// The shape of the cell, as parts of the em: the same for all four styles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Units of the first style.
    pub em: f32,
    pub cell: f32,
    pub top: f32,
    pub bottom: f32,
    /// Height of small letters and of capitals.
    pub x: Option<f32>,
    pub cap: Option<f32>,
}
pub struct Job<'a> {
    pub letters: &'a Font,
    /// The first style of the family: all others take the widths of their signs from it.
    pub first: Option<&'a Font>,
    pub fake_bold: bool,
    pub fake_italic: bool,
    pub names: Names,
    /// Press letters of different widths into cells.
    pub force: bool,
    pub frame: Frame,
    /// Is the line higher or lower than the letters' own font wants it?
    pub new_line: bool,
    pub freeze: Vec<Tag>,
    /// p plain, d dot, s slash.
    pub zero: Option<char>,
    pub own_joined: bool,
    pub joined: Option<Joined<'a>>,
    /// Joined signs that the engine draws from the measures of the letters.
    pub drawn: Vec<String>,
    pub arabic: Option<Arabic<'a>>,
    pub extras: Vec<Extra<'a>>,
    /// Which signs the engine draws itself.
    pub draw: Vec<(u32, u32)>,
    pub only: Option<BTreeSet<u32>>,
    pub embedding: u16,
    /// Compare the joined signs with the font that they come from.
    pub test: bool,
}
#[derive(Default)]
pub struct Report {
    pub glyphs: usize,
    pub chars: usize,
    pub cell: u16,
    pub upem: u16,
    pub parts: Vec<String>,
    pub notes: Vec<String>,
    /// Rows of signs that become joined ones.
    pub rows: Vec<String>,
}
impl Report {
    fn note(&mut self, code: &str, more: &str) {
        self.notes.push(format!("{{\"code\":{}{}{more}}}", q(code), if more.is_empty() { "" } else { "," }));
    }
}

/// Upper and lower edge of the line. Programs read three different pairs of numbers; the new font writes the same into all.
pub fn line(f: &Font) -> (f32, f32) {
    let (h, o) = (f.table(b"hhea"), f.table(b"OS/2"));
    let set = |a: i16, d: i16, gap: i16| { let g = gap.max(0) as f32; let up = crate::num::floor(g / 2.0); (a as f32 + up, d as f32 - (g - up)) };
    let hhea = set(h.i16(4), h.i16(6), h.i16(8));
    if o.len() < 78 {
        return sane(hhea, f.upem);
    }
    let (typo, win) = (set(o.i16(68), o.i16(70), o.i16(72)), (o.u16(74) as f32, -(o.u16(76) as f32)));
    let high = |x: (f32, f32)| x.0 - x.1;
    let like = |a: (f32, f32), b: (f32, f32)| (high(a) - high(b)).abs() < high(b) * 0.03;
    let (first, other) = if o.u16(62) & 0x80 != 0 { (typo, win) } else { (win, typo) };
    sane(if like(first, hhea) { first } else if like(other, hhea) { other } else { win }, f.upem)
}
fn sane(x: (f32, f32), em: f32) -> (f32, f32) {
    let h = x.0 - x.1;
    if h < em * 0.5 || h > em * 4.0 || x.0 <= 0.0 { (em * 0.95, em * -0.25) } else { x }
}
/// The cell of the first style. All other styles follow it. `line`: the wanted height, as a part of the em.
pub fn frame(f: &Font, force: Option<f32>, line_height: Option<f32>) -> Result<Frame, Fault> {
    // A coding font without the basic letters and signs is none.
    if let Some(c) = (0x21..0x7Fu32).find(|c| f.glyph(*c).is_none()) {
        return fault("letters_missing", char::from_u32(c).unwrap_or(' '));
    }
    let cell = match (force, f.cell()) {
        (_, Some(c)) => c / f.upem,
        (Some(w), None) => w,
        (None, None) => return fault("not_fixed", f.family()),
    };
    // Narrower or wider than any coding font: the numbers in the file are wrong.
    if !(0.2..=1.6).contains(&cell) { return fault("damaged", "hmtx"); }
    let (mut t, mut b) = line(f);
    (t, b) = (t / f.upem, b / f.upem);
    if let Some(l) = line_height {
        let more = (l.clamp(0.7, 3.0) - (t - b)) / 2.0;
        (t, b) = (t + more, b - more);
    }
    // The line of the letters stays inside.
    if b > 0.0 { (t, b) = (t - b, 0.0); }
    Ok(Frame { em: f.upem, cell, top: t, bottom: b, x: f.top('x').map(|x| x / f.upem), cap: f.top('H').map(|x| x / f.upem) })
}
/// Accents and vowel signs that are written after a letter and stand over it. They never take a cell of their own.
pub fn combining(c: u32) -> bool {
    matches!(c, 0x300..=0x36F | 0x483..=0x489 | 0x591..=0x5BD | 0x5BF | 0x5C1..=0x5C2 | 0x5C4..=0x5C5 | 0x5C7 | 0x610..=0x61A | 0x64B..=0x65F | 0x670 | 0x6D6..=0x6DC | 0x6DF..=0x6E4 | 0x6E7..=0x6E8 | 0x6EA..=0x6ED
        | 0xE31 | 0xE34..=0xE3A | 0xE47..=0xE4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20F0 | 0x3099..=0x309A | 0xFE20..=0xFE2F)
}
/// Signs that never lean and never get thicker: they must touch their neighbours.
fn stiff(c: u32) -> bool {
    matches!(c, 0x2500..=0x259F | 0x2800..=0x28FF | 0xE000..=0xF8FF | 0xF0000..)
}

pub fn mix(j: &Job) -> Result<(Vec<u8>, Report), Fault> {
    let f = j.letters;
    let mut r = Report::default();
    // Another font for one style can have units in which the cell of the family is no whole number: then this style takes the units of the first one.
    let exact = j.frame.cell * f.upem;
    let em = if (exact - round(exact)).abs() > 0.01 { j.frame.em } else { f.upem };
    let cell = round(j.frame.cell * em);
    let c = Cell { w: cell, top: round(j.frame.top * em), bottom: round(j.frame.bottom * em), upem: em };
    if let Some(c) = (0x21..0x7Fu32).find(|c| f.glyph(*c).is_none()) {
        return fault("letters_missing", char::from_u32(c).unwrap_or(' '));
    }
    if f.glyph(0x4D).and_then(|g| f.outline(g as usize)).is_none_or(|o| o.is_empty()) {
        return fault("letters_missing", 'M');
    }
    let own = f.cell();
    // Letters of a font with another cell get another size, so that all styles have the same widths.
    let size = match own { Some(o) if !j.force && (o - cell).abs() > 0.5 || em != f.upem => cell / o, _ => 1.0 };
    let force = j.force && own.is_none();
    if own.is_none() && !force {
        return fault("not_fixed", f.family());
    }
    let redraw = f.is_cff() || f.is_moved() || j.fake_bold || j.fake_italic || size != 1.0 || force;
    let mut b = Build { base: f, glyphs: Vec::with_capacity(f.n + 4096), store: Vec::with_capacity(400_000), cmap: (*f.cmap).clone(), parts: BTreeSet::new(), moved: BTreeMap::new(), hints: !redraw, most: (0, 0) };
    let stiffs: BTreeSet<u16> = if j.fake_bold || j.fake_italic { b.cmap.iter().filter(|x| stiff(*x.0)).map(|x| *x.1).collect() } else { BTreeSet::new() };
    let pen = f.glyph(0x2D).and_then(|g| f.outline(g as usize)).and_then(|o| o.bounds()).map(|b| b.h() * size).filter(|h| *h > em * 0.01 && *h < em * 0.25).unwrap_or(em * 0.08);
    let middle = f.top('x').map_or(em * 0.5, |x| x * size) / 2.0;
    let mut kinds = Kinds::read(f).unwrap_or_default();
    let mut kind: BTreeMap<u16, u16> = kinds.kind.0.iter().copied().collect();
    if kind.is_empty() {
        kind = b.cmap.range(0x300..0x370).map(|x| (*x.1, 3)).collect();
    }
    let mut broken = 0;
    for g in 0..f.n {
        if !redraw {
            let d = f.raw(g);
            let adv = f.plain_adv(g) as u16;
            // A wrong box around a glyph makes some programs cut it off, a wrong bit makes browsers refuse the font: such a glyph is written anew.
            let near = |o: &Outline, by: f32| o.bounds().is_some_and(|k| [k.x0, k.y0, k.x1, k.y1].iter().enumerate().all(|(i, v)| (v - d.i16(2 + i * 2) as f32).abs() <= by));
            let ok = d.is_empty() || if d.i16(0) < 0 {
                parts(d).is_some_and(|p| { b.parts.extend(p.iter().map(|p| p.glyph)); true }) && f.as_written(g).is_some_and(|o| near(&o, 2.0))
            } else {
                Outline::decode_strict(d).filter(|o| o.1 && near(&o.0, 0.0)).is_some_and(|(o, _)| { b.most = (b.most.0.max(o.p.len() as u16), b.most.1.max(o.ends.len() as u16)); true })
            };
            if ok {
                // The left edge of a glyph made of parts: here programs disagree when the number is wrong, so it is always right.
                b.glyphs.push(Glyph { body: Body::Old(g as u16), adv, lsb: if d.i16(0) < 0 && !d.is_empty() { d.i16(2) } else { f.plain_lsb(g) } });
            } else {
                let o = f.outline(g);
                broken += o.is_none() as usize;
                b.push(&o.unwrap_or_default(), adv as f32, false)?;
            }
            continue;
        }
        let (mut o, mut adv) = f.full(g).unwrap_or_else(|| { broken += 1; (Outline::default(), f.plain_adv(g)) });
        if size != 1.0 {
            o = o.moved(Move::size(size));
            adv *= size;
        }
        let hard = stiffs.contains(&(g as u16));
        if j.fake_bold && !hard {
            let by = cell * 0.055;
            o = o.clockwise().bolder(by, by * 0.7);
        }
        if j.fake_italic && !hard {
            o = o.moved(Move { skew: SLANT, dx: -SLANT * middle, ..Move::NONE });
        }
        if force && kind.get(&(g as u16)) != Some(&3) {
            (o, adv) = (press(&o, adv, c), cell);
        }
        // A width of 0.98 cells is a slip of the pen
        let n = round(adv / cell);
        if (adv - n * cell).abs() < cell * 0.02 { adv = n * cell; }
        b.push(&o, adv, j.fake_bold)?;
    }
    for ch in [0x20, 0xA0] {
        if !b.cmap.contains_key(&ch) {
            let g = b.push(&Outline::default(), cell, false)?;
            b.cmap.insert(ch, g);
        }
    }
    if broken > 0 {
        r.note("broken_glyphs", &format!("\"count\":{broken}"));
    }
    if f.is_cff() { r.note("otf_becomes_ttf", ""); }
    if j.fake_bold { r.note("bold_is_made", ""); }
    if j.fake_italic { r.note("italic_is_made", ""); }
    if force { r.note("letters_pressed", ""); }
    if size != 1.0 { r.note("letters_resized", &format!("\"percent\":{}", round(size * f.upem / em * 100.0))); }

    // Some makers give accents a cell of their own, others none. Here they have none in every style, and stand over the sign before them.
    let mut slid: BTreeMap<u16, f32> = BTreeMap::new();
    {
        let mut spacing: BTreeSet<u16> = BTreeSet::new();
        let mut accents: BTreeSet<u16> = kind.iter().filter(|k| *k.1 == 3).map(|k| *k.0).collect();
        for (ch, g) in &b.cmap { if combining(*ch) { accents.insert(*g); } else { spacing.insert(*g); } }
        for g in accents.iter().filter(|g| !spacing.contains(g) && b.glyphs.get(**g as usize).is_some_and(|x| x.adv > 0)).copied().collect::<Vec<_>>() {
            let a = b.glyphs[g as usize].adv as f32;
            let o = outline_of(&b, g).unwrap_or_default();
            b.replace(g, &o.moved(Move { dx: -a, ..Move::NONE }), 0.0, false)?;
            kind.entry(g).or_insert(3);
            slid.insert(g, -a);
        }
        // One shape for the accent and for the sign that stands alone: the accent gets its own.
        for (ch, g) in b.cmap.iter().filter(|x| combining(*x.0) && spacing.contains(x.1)).map(|x| (*x.0, *x.1)).collect::<Vec<_>>() {
            let a = b.glyphs[g as usize].adv as f32;
            if a == 0.0 { continue; }
            let o = outline_of(&b, g).unwrap_or_default();
            let new = b.push(&o.moved(Move { dx: -a, ..Move::NONE }), 0.0, false)?;
            b.cmap.insert(ch, new);
            kind.insert(new, 3);
        }
    }

    // Signs of the first font whose width is not a whole number of cells
    let mut users: BTreeMap<u16, u16> = BTreeMap::new();
    b.cmap.values().for_each(|g| *users.entry(*g).or_insert(0) += 1);
    let basic: BTreeSet<u16> = (0x20..0x7F).filter_map(|c| b.cmap.get(&c).copied()).collect();
    let odd: Vec<u16> = (0..b.count() as u16).filter(|g| { let (a, c) = (b.glyphs[*g as usize].adv, (cell as u16).max(1)); a % c != 0 || a / c > 16 || (a != c && basic.contains(g)) }).collect();
    // Signs that are never seen, such as the mark at the start of a file: they take no room, in all styles.
    let unseen: BTreeSet<u16> = [(0x200B, 0x200F), (0x202A, 0x202E), (0x2060, 0x206F), (0xFEFF, 0xFEFF)].iter().flat_map(|x| b.cmap.range(x.0..=x.1)).map(|x| *x.1).filter(|g| !basic.contains(g)).collect();
    let mut none = 0;
    for g in &odd {
        let a = b.glyphs[*g as usize].adv as f32;
        let o = outline_of(&b, *g).unwrap_or_default();
        if o.is_empty() && unseen.contains(g) {
            b.replace(*g, &o, 0.0, false)?;
            none += 1;
            continue;
        }
        // Empty and without a character, such as "NULL" in JetBrains Mono Bold: it is repaired, but nobody can ever see it, so nobody has to know it.
        if o.is_empty() && !users.contains_key(g) { none += 1; }
        let n = if basic.contains(g) { 1.0 } else { round(a / cell).clamp(1.0, 16.0) };
        b.replace(*g, &press(&o, a, Cell { w: cell * n, ..c }), cell * n, false)?;
    }
    for g in unseen.iter().filter(|g| b.glyphs[**g as usize].adv != 0).copied().collect::<Vec<_>>() {
        if outline_of(&b, g).is_none_or(|o| o.is_empty()) { b.replace(g, &Outline::default(), 0.0, false)?; }
    }
    // Every sign has as many cells as in the first style, also when this style comes from another font.
    if let (Some(first), false) = (j.first, force) {
        if let Some(w) = first.cell() {
            let mut fit: BTreeMap<u16, f32> = BTreeMap::new();
            for (ch, g) in b.cmap.iter().filter(|x| !basic.contains(x.1)) {
                let Some(o) = first.glyph(*ch) else { continue };
                let (now, want) = (b.glyphs[*g as usize].adv as f32 / cell, round(first.adv(o as usize) / w));
                if now >= 1.0 && want >= 1.0 && now != want.min(16.0) && !combining(*ch) { fit.insert(*g, want.min(16.0)); }
            }
            for (g, n) in fit {
                let o = outline_of(&b, g).unwrap_or_default();
                let a = b.glyphs[g as usize].adv as f32;
                b.replace(g, &press(&o, a, Cell { w: cell * n, ..c }), cell * n, false)?;
            }
        }
    }
    if odd.len() > none && !force {
        // Which ones: the first twelve that have a character of their own.
        let signs: String = b.cmap.iter().filter(|x| odd.binary_search(x.1).is_ok() && !unseen.contains(x.1) && !combining(*x.0)).filter_map(|x| char::from_u32(*x.0)).take(12).collect();
        r.note("odd_widths", &format!("\"count\":{},\"signs\":{}", odd.len() - none, q(&signs)));
    }

    let read = |places: bool| Layout::read(f, places);
    let rules = read(false);
    if rules.is_none() || Kinds::read(f).is_none() { r.note("rules_damaged", ""); }
    let good = Kinds::read(f).is_some();
    let base_rules = rules.filter(|_| good).unwrap_or_default();
    let mut swap = NewLayout::from(f, base_rules.clone(), false);
    if base_rules.lookups.is_empty() { swap.old.clear(); }
    let mut places = match if redraw && (size != 1.0 || force) { None } else { read(true).filter(|_| good) } {
        Some(l) => { let e = l.lookups.is_empty(); let mut n = NewLayout::from(f, l, true); if e { n.old.clear(); } n }
        None => NewLayout { places: true, ..NewLayout::default() },
    };
    places.remove(&[*b"kern"]);
    places.slide(&slid);

    // Built-in choices become the normal signs
    for t in &j.freeze {
        let v = base_rules.feature(t);
        let simple = v.iter().all(|l| base_rules.lookups[*l as usize].subs.iter().all(|s| matches!(s, Sub::Single(_) | Sub::Alternate(_))));
        let name = q(&String::from_utf8_lossy(t));
        if v.is_empty() {
            r.note("no_such_choice", &format!("\"tag\":{name}"));
        } else if simple {
            let mut to: BTreeMap<u16, u16> = BTreeMap::new();
            for l in &v {
                let mut one: BTreeMap<u16, u16> = BTreeMap::new();
                for s in &base_rules.lookups[*l as usize].subs {
                    match s {
                        Sub::Single(v) => v.iter().for_each(|x| { one.entry(x.0).or_insert(x.1); }),
                        Sub::Alternate(v) => v.iter().for_each(|x| if let Some(y) = x.1.first() { one.entry(x.0).or_insert(*y); }),
                        _ => {}
                    }
                }
                to.values_mut().for_each(|g| if let Some(n) = one.get(g) { *g = *n; });
                one.iter().for_each(|(a, z)| { to.entry(*a).or_insert(*z); });
            }
            let old: Vec<(u16, Glyph)> = to.iter().map(|(a, z)| (*a, b.glyphs[*z as usize])).collect();
            for (g, from) in old { b.take(g, from)?; }
            r.parts.push(format!("{{\"part\":\"choice\",\"tag\":{name},\"signs\":{}}}", to.len()));
        } else {
            swap.add(None, *b"calt", &v);
            r.parts.push(format!("{{\"part\":\"choice\",\"tag\":{name},\"rules\":{}}}", v.len()));
        }
    }
    if let Some(how) = j.zero {
        let g = b.cmap.get(&0x30).copied().unwrap_or(0);
        let shape = outline_of(&b, g);
        match shape.and_then(|o| draw::zero(&if j.fake_italic { o.moved(Move { skew: -SLANT, dx: SLANT * middle, ..Move::NONE }) } else { o }, how, pen)) {
            Some(o) => {
                let o = if j.fake_italic { o.moved(Move { skew: SLANT, dx: -SLANT * middle, ..Move::NONE }) } else { o };
                b.replace(g, &o, cell, false)?;
                r.parts.push(format!("{{\"part\":\"zero\",\"how\":{}}}", q(match how { 'p' => "plain", 'd' => "dot", _ => "slash" })));
            }
            None => r.note("zero_not_possible", ""),
        }
    }

    // Icons and other scripts
    let here = |c: u32| j.only.as_ref().is_none_or(|o| o.contains(&c));
    let caps = j.frame.cap.map(|h| h * em);
    let line = icons::Line { w: cell, bottom: c.bottom, top: c.top, cap: caps, em };
    for e in &j.extras {
        let s = match (&e.how, e.font.cell()) { (How::Rule(Rule { fit: Fit::Letters | Fit::Keep, .. }), Some(w)) => cell / w, _ => em / e.font.upem };
        let corners = |c: u32| e.font.glyph(c).and_then(|g| e.font.outline(g as usize)).and_then(|o| o.tidy().bounds());
        let whole = match &e.how {
            How::Rule(r) if r.together => e.chars.iter().flat_map(|x| e.font.cmap.range(x.0..=x.1)).filter_map(|x| corners(*x.0)).reduce(Bounds::with),
            _ => None,
        };
        let mut groups: BTreeMap<usize, Option<Bounds>> = BTreeMap::new();
        let (mut added, mut replaced, mut kept, mut empty, mut damaged) = (0, 0, 0, 0, 0);
        for (&ch, &g) in e.chars.iter().flat_map(|x| e.font.cmap.range(x.0..=x.1)) {
            if ch < 0x20 || !here(ch) { continue; }
            let old = b.cmap.contains_key(&ch);
            if old && (!e.wins || matches!(e.how, How::Icons(_)) && icons::keeps(ch)) { kept += 1; continue; }
            let Some((o, adv)) = e.font.full(g as usize) else { damaged += 1; continue };
            let o = o.tidy();
            let Some(ink) = o.bounds() else { empty += 1; continue };
            let (m, cells) = match &e.how {
                How::Rule(r) => { let like = if r.cells == 0 { e.first.glyph(ch).and_then(|g| e.first.full(g as usize)).and_then(|(o, a)| Some((o.bounds()?, a))) } else { None };
                    let n = if ch < 0x7F { 1.0 } else { let (i, a) = like.unwrap_or((ink, adv)); r.wide(c, i, a, s) }; (r.place(c, ink, whole, adv, s, n), n) }
                How::Icons(k) => {
                    let grow = |b: Bounds| Bounds { x0: b.x0 * s, y0: b.y0 * s, x1: b.x1 * s, y1: b.y1 * s };
                    let all = icons::group(ch).and_then(|(i, flat)| groups.entry(i).or_insert_with(|| icons::members(i).filter_map(&corners).reduce(Bounds::with)).map(|b| (grow(b), flat)));
                    let mut m = icons::place(ch, *k, &line, grow(ink), all);
                    (m.sx, m.sy) = (m.sx * s, m.sy * s);
                    (m, 1.0)
                }
            };
            let mut o = o.clockwise().moved(m);
            // Letters and digits follow the style; icons and prompt signs stay as they are.
            if matches!(e.how, How::Rule(Rule { fit: Fit::Letters | Fit::Keep, .. })) && !stiff(ch) {
                if e.fake_bold { o = o.bolder(cell * 0.055, cell * 0.04); }
                if e.fake_italic { o = o.moved(Move { skew: SLANT, dx: -SLANT * middle, ..Move::NONE }); }
            }
            b.set(ch, &users, &o, cell * cells, e.fake_bold)?;
            if old { replaced += 1 } else { added += 1 }
        }
        r.parts.push(format!("{{\"part\":{},\"from\":{},\"added\":{added},\"replaced\":{replaced},\"kept\":{kept},\"empty\":{empty},\"damaged\":{damaged}}}", q(if matches!(e.how, How::Icons(_)) { "icons" } else { "signs" }), q(&e.font.family())));
    }
    for x in &j.draw {
        for ch in x.0..=x.1 {
            if let Some(o) = draw::sign(ch, c, pen) {
                b.set(ch, &users, &o, cell, true)?;
            }
        }
    }
    if j.new_line && b.cmap.contains_key(&0x2502) && !j.draw.iter().any(|x| x.0 <= 0x2502 && x.1 >= 0x2502) {
        r.note("lines_have_gaps", "");
    }

    // Joined signs
    let all_joined = [*b"calt", *b"liga", *b"clig", *b"dlig"];
    if !j.own_joined || force {
        swap.remove(&all_joined);
    }
    let mut compare = None;
    if !j.drawn.is_empty() {
        let corners = |ch: char| b.cmap.get(&(ch as u32)).and_then(|g| outline_of(&b, *g)).and_then(|o| o.bounds());
        if let Some(k) = draw::Ink::of(&corners, cell, em) {
            let mut rows = Vec::new();
            let empty = b.push(&Outline::default(), cell, false)?;
            kind.insert(empty, 1);
            for w in &j.drawn {
                let Some(o) = draw::joined(w, &k) else { r.note("no_such_drawing", &format!("\"row\":{}", q(w))); continue };
                let glyphs: Vec<u16> = w.chars().filter_map(|c| b.cmap.get(&(c as u32)).copied()).collect();
                let g = b.push(&o.moved(Move { dx: -cell * (glyphs.len() as f32 - 1.0), ..Move::NONE }), cell, true)?;
                kind.insert(g, 1);
                rows.push((glyphs, g));
            }
            let of = |s: &str| -> Vec<u16> { s.chars().filter_map(|c| b.cmap.get(&(c as u32)).copied()).collect() };
            let (busy, before) = (of("=<>-|:"), of("!~^"));
            let n = rows.len();
            if n > 0 {
                swap.need(*b"DFLT");
                swap.need(*b"latn");
                let first = swap.count();
                swap.new.extend(joined::drawn(rows, empty, &busy, &before).into_iter().map(|mut l| { shift(&mut l, first); l }));
                let names: Vec<Tag> = swap.scripts.iter().map(|s| s.0).filter(|t| t != b"arab").collect();
                let v: Vec<u16> = (first..first + n as u16).collect();
                names.iter().for_each(|s| swap.add(Some(*s), *b"calt", &v));
                r.parts.push(format!("{{\"part\":\"joined_drawn\",\"rows\":{n}}}"));
            }
        }
    }
    if let Some(x) = &j.joined {
        match graft(&mut b, x, c, size, &users, &mut kind, &mut r)? {
            Some((lookups, features, to)) => {
                swap.need(*b"DFLT");
                swap.need(*b"latn");
                let first = swap.count();
                swap.new.extend(lookups.into_iter().map(|mut l| { shift(&mut l, first); l }));
                let names: Vec<Tag> = swap.scripts.iter().map(|s| s.0).filter(|t| t != b"arab").collect();
                for (t, v) in features {
                    let v: Vec<u16> = v.iter().map(|l| l + first).collect();
                    names.iter().for_each(|s| swap.add(Some(*s), t, &v));
                }
                compare = Some((x, to));
            }
            None => swap.remove(&[]),
        }
    }

    if let Some(a) = &j.arabic {
        let (rules, points) = arabic(&mut b, a, c, &users, &mut kind, &mut r)?;
        for (l, list) in [(&mut swap, rules), (&mut places, points)] {
            l.scripts.retain(|s| s.0 != *b"arab");
            if list.is_empty() { continue; }
            l.need(*b"arab");
            let first = l.count();
            // A row of signs inside Arabic runs from right to left; an arrow would point the wrong way.
            // Letters with an Arabic of their own bring rules for its forms: they would turn the new letters back into the old ones.
            l.scripts.iter_mut().filter(|s| s.0 == *b"arab").for_each(|s| s.1.iter_mut().for_each(|x| x.1.retain(|f| !all_joined.contains(&f.0) && !arabic::OWN.contains(&f.0))));
            for (i, (t, k)) in list.into_iter().enumerate() {
                l.new.push(k);
                l.add(Some(*b"arab"), t, &[first + i as u16]);
            }
        }
    }
    // Signs right after an Arabic or Hebrew word are read with the rules of that script, from the right. A font without rules for it falls back on the general ones,
    // and "=>" then came out as "greater or equal". So these scripts are always there, without joined signs. A script that the letters bring themselves stays as it is.
    if swap.scripts.iter().any(|s| s.1.iter().any(|l| l.1.iter().any(|x| all_joined.contains(&x.0)))) {
        for t in [*b"arab", *b"hebr"] {
            if swap.scripts.iter().any(|s| s.0 == t) { continue; }
            swap.need(t);
            swap.scripts.iter_mut().filter(|s| s.0 == t).for_each(|s| s.1.iter_mut().for_each(|x| x.1.retain(|f| !all_joined.contains(&f.0))));
        }
    }

    kinds.kind.0 = kind.into_iter().filter(|k| k.1 != 0 && (k.0 as usize) < b.count()).collect();
    let slant = if j.fake_italic { SLANT } else if j.names.italic { let a = f.table(b"post").u32(4) as i32 as f32 / 65536.0; if a < -1.0 && a > -30.0 { let x = -a / 57.29578; x + x * x * x / 3.0 } else { SLANT } } else { 0.0 };
    let bytes = b.write(&j.names, &Measures { cell, top: c.top, bottom: c.bottom, slant, embedding: j.embedding, em, size }, Some(&swap), Some(&places), &kinds)?;
    (r.glyphs, r.chars, r.cell, r.upem) = (b.count(), b.cmap.len(), cell as u16, em as u16);
    if j.test {
        test(&bytes, compare, &b, &mut r)?;
    }
    Ok((bytes, r))
}
/// The shape of a glyph as it stands in the new font now.
fn outline_of(b: &Build, g: u16) -> Option<Outline> {
    match b.glyphs.get(g as usize)?.body {
        Body::Old(o) => b.base.outline(o as usize),
        Body::New(a, l) => Outline::decode(crate::read::Data(&b.store[a as usize..(a + l) as usize])),
    }
}
/// A glyph into the middle of its cells, narrower when it must be.
fn press(o: &Outline, adv: f32, c: Cell) -> Outline {
    let Some(b) = o.bounds() else { return o.clone() };
    let k = ((c.w * 0.94) / b.w().max(1.0)).min(1.0);
    let dx = ((c.w - adv * k) / 2.0).max(c.w * 0.03 - b.x0 * k).min(c.w * 0.97 - b.x1 * k);
    o.moved(Move { sx: k, dx, ..Move::NONE })
}
fn shift(l: &mut Lookup, by: u16) {
    for s in &mut l.subs {
        match s {
            Sub::Rules(v) => v.iter_mut().flat_map(|x| &mut x.1).flat_map(|r| &mut r.acts).for_each(|a| a.1 += by),
            Sub::Classed { sets, .. } => sets.iter_mut().flatten().flat_map(|r| &mut r.acts).for_each(|a| a.1 += by),
            Sub::Covers { acts, .. } => acts.iter_mut().for_each(|a| a.1 += by),
            _ => {}
        }
    }
}

type Grafted = (Vec<Lookup>, Vec<(Tag, Vec<u16>)>, BTreeMap<u16, u16>);
fn graft(b: &mut Build, x: &Joined, c: Cell, size: f32, users: &BTreeMap<u16, u16>, kind: &mut BTreeMap<u16, u16>, r: &mut Report) -> Result<Option<Grafted>, Fault> {
    let from = q(&x.font.family());
    let Some(w) = x.font.cell() else {
        r.note("joined_not_fixed", &format!("\"from\":{from}"));
        return Ok(None);
    };
    let s = c.w / w;
    // The bars of "=" at the same height in both fonts, or a row of signs looks broken.
    let bars = |f: &Font, k: f32| f.glyph(0x3D).and_then(|g| f.outline(g as usize)).and_then(|o| o.bounds()).map(|b| ((b.y0 + b.y1) / 2.0 * k, b.h() * k));
    let thick = |f: &Font, k: f32| f.glyph(0x2D).and_then(|g| f.outline(g as usize)).and_then(|o| o.bounds()).map(|b| b.h() * k);
    let up = match (bars(b.base, size), bars(x.font, s)) { (Some(a), Some(z)) if !x.signs => a.0 - z.0, _ => 0.0 };
    let m = Move { dy: up, ..Move::size(s) };
    if let (Some(a), Some(z), false) = (thick(b.base, size), thick(x.font, s), x.signs) {
        if (z / a - 1.0).abs() > 0.1 {
            r.note("joined_other_thickness", &format!("\"percent\":{}", round(z / a * 100.0)));
        }
    }
    if x.signs {
        for ch in (0x21..0x7Fu32).filter(|c| !char::from_u32(*c).is_some_and(|c| c.is_alphanumeric())) {
            if let Some(o) = x.font.glyph(ch).and_then(|g| x.font.outline(g as usize)) {
                b.set(ch, users, &o.clockwise().moved(m), c.w, false)?;
            }
        }
    }
    let Some((mut t, to)) = joined::take(x.font, x.rules, &b.cmap, &x.more, b.count() as u16) else {
        r.note("joined_too_tangled", &format!("\"from\":{from}"));
        return Ok(None);
    };
    if t.lookups.is_empty() {
        r.note("joined_none", &format!("\"from\":{from}"));
        return Ok(None);
    }
    let mut odd = 0;
    for g in &t.glyphs {
        let (o, adv) = x.font.full(*g as usize).map_or((Outline::default(), w), |(o, a)| (o.tidy(), a));
        let n = round(adv / w);
        if (adv / w - n).abs() > 0.02 { odd += 1; }
        let id = b.push(&o.clockwise().moved(m), n * c.w, false)?;
        kind.insert(id, match x.rules.kinds.kind.of(*g) { 0 => 1, k => k });
    }
    if odd > 0 { r.note("joined_odd_widths", &format!("\"count\":{odd}")); }
    if !x.without.is_empty() {
        let k = Kinds { kind: crate::layout::Classes(kind.iter().map(|x| (*x.0, *x.1)).collect()), ..Kinds::default() };
        for (w, off, also) in joined::switch_off(&mut t, &k, &x.without, &|c| b.cmap.get(&c).copied()) {
            if !off { r.note("joined_stays", &format!("\"row\":{}", q(&w))); }
            if !also.is_empty() { r.note("joined_also_off", &format!("\"row\":{},\"also\":{}", q(&w), crate::json::list(also.iter().map(|s| q(s))))); }
        }
        // Rules can be empty now
        t.lookups.iter_mut().for_each(|l| if l.subs.is_empty() { l.subs.push(Sub::Covers { back: vec![], input: vec![vec![0]], ahead: vec![], acts: vec![] }); l.kind = 6; });
    }
    r.parts.push(format!("{{\"part\":\"joined\",\"from\":{from},\"glyphs\":{},\"rules\":{},\"letters_left_out\":{}}}", t.glyphs.len(), t.lookups.len(), t.letters));
    Ok(Some((t.lookups, t.features, to)))
}

/// The size of the Arabic letters as a part of their drawn size, and which of them get two cells. Asked for the first style; `bold` only
/// says how much room its letters need, because all styles get one size and the bold ones hang a little lower.
pub fn arabic_size(p: &Plan, bold: Option<&Plan>, f: Frame, scale: f32, wide: Wide) -> (f32, BTreeSet<(u32, u8)>) {
    // Designers draw Arabic to fit their own Latin letters: the same small letters, the same Arabic.
    let like = match (f.x, p.x_height) { (Some(x), Some(y)) if y > 0.0 => x / (y / p.upem), _ => f.cap.map_or(1.0, |h| h / (p.alef / p.upem)) }.clamp(0.85, 1.15);
    // The basic letters stay inside the line when they get only a little smaller by that.
    let room = [Some(p), bold].into_iter().flatten().map(|p| {
        let core = p.letters.iter().filter(|l| (0x620..0x64B).contains(&l.0)).flat_map(|l| l.1.iter().flatten()).chain(p.pairs.iter().flat_map(|x| x.1.iter())).filter_map(|s| s.out.bounds()).reduce(Bounds::with);
        core.map_or(like, |k| if k.y1 > 0.0 && k.y0 < 0.0 { (f.top * p.upem / k.y1).min(f.bottom * p.upem / k.y0) } else { like })
    }).fold(f32::MAX, f32::min);
    let size = like.min(room.max(like * 0.88)) * scale;
    let c = Cell { w: f.cell * p.upem, top: f.top * p.upem, bottom: f.bottom * p.upem, upem: p.upem };
    let mut two = BTreeSet::new();
    for (ch, forms) in &p.letters {
        for (k, s) in forms.iter().enumerate() {
            if s.as_ref().is_some_and(|s| arabic::cells(s, c.w, size, wide) > 1.0) { two.insert((*ch, k as u8)); }
        }
    }
    (size, two)
}
#[allow(clippy::type_complexity)]
fn arabic(b: &mut Build, a: &Arabic, c: Cell, users: &BTreeMap<u16, u16>, kind: &mut BTreeMap<u16, u16>, r: &mut Report) -> Result<(Vec<(Tag, Lookup)>, Vec<(Tag, Lookup)>), Fault> {
    let p = a.plan;
    let unit = c.upem / p.upem;
    // Designers draw Arabic to fit their own Latin letters: the same small letters, the same Arabic.
    let s = unit * a.size;
    let up = a.up * c.upem;
    let mut m = arabic::Made::default();
    let mut ends = (0f32, 0f32);
    let mut thin: Vec<u32> = Vec::new();
    let mut look = |o: &Outline| if let Some(k) = o.bounds() { ends = (ends.0.max(k.y1), ends.1.min(k.y0)); };
    let points = |mv: Move, at: &Vec<Vec<Option<(f32, f32)>>>| -> Vec<Vec<Option<(f32, f32)>>> { at.iter().map(|row| row.iter().map(|p| p.map(|p| mv.go(p.0, p.1))).collect()).collect() };
    let old: BTreeMap<u32, u32> = arabic::OLD_FORMS.iter().copied().collect();
    let mut wide = 0;
    for (ch, forms) in &p.letters {
        let mut ids = [None; 4];
        for (k, shape) in forms.iter().enumerate() {
            let Some(shape) = shape else { continue };
            let (o, n, mv, narrow) = arabic::fit(shape, p.bar, c, s, up, if a.two.contains(&(*ch, k as u8)) { 2.0 } else { 1.0 });
            let core = (0x620..0x64B).contains(ch);
            if core && narrow < 0.62 && !thin.contains(ch) { thin.push(*ch); }
            if n > 1.0 { wide += 1; }
            if core { look(&o); }
            let id = if k == 0 { b.set(*ch, users, &o, c.w * n, true)? } else { b.push(&o, c.w * n, true)? };
            kind.insert(id, 1);
            ids[k] = Some(id);
            if !shape.at.is_empty() { m.points.push((id, points(mv, &shape.at))); }
            if let Some(code) = old.get(ch) {
                let code = code + [0, 1, 3, 2][k];
                let id = if n > 1.0 { let (o, ..) = arabic::fit(shape, p.bar, c, s, up, 1.0); b.push(&o, c.w, true)? } else { id };
                b.cmap.insert(code, id);
            }
        }
        m.letters.push((*ch, ids));
    }
    for (alef, shapes) in &p.pairs {
        let mut ids = [0; 2];
        for (k, shape) in shapes.iter().enumerate() {
            let (o, n, mv, _) = arabic::fit(shape, p.bar, c, s, up, 2.0);
            look(&o);
            ids[k] = b.push(&o, c.w * n, true)?;
            kind.insert(ids[k], 2);
            m.points.push((ids[k], points(mv, &shape.at)));
            if let Some(code) = arabic::OLD_PAIRS.iter().find(|x| x.0 == *alef) {
                let (o, ..) = arabic::fit(shape, p.bar, c, s, up, 1.0);
                let id = b.push(&o, c.w, true)?;
                b.cmap.insert(code.1 + k as u32, id);
            }
        }
        m.pairs.push((*alef, ids));
    }
    for (ch, o, at) in &p.marks {
        let mv = Move { dx: c.w / 2.0 - at.0 * s, dy: up, ..Move::size(s) };
        let id = b.set(*ch, users, &o.moved(mv), 0.0, true)?;
        kind.insert(id, 3);
        m.marks.push((id, (c.w / 2.0, up)));
    }
    m.stack = p.stack.iter().map(|x| (x.0, x.1, (c.w / 2.0 + (x.2 .0 - p.marks[x.1].2 .0) * s, up + x.2 .1 * s))).collect();
    r.parts.push(format!("{{\"part\":\"arabic\",\"letters\":{},\"pairs\":{},\"marks\":{},\"two_cells\":{wide},\"size\":{}}}", m.letters.len(), m.pairs.len(), m.marks.len(), round(s / unit * 100.0)));
    if ends.0 > c.top + 1.0 || ends.1 < c.bottom - 1.0 {
        // The line grows by the same amount above and below, so this height has room for everything.
        let need = (c.top - c.bottom + 2.0 * (ends.0 - c.top).max(c.bottom - ends.1)) / c.upem;
        r.note("arabic_over_line", &format!("\"line\":{},\"above\":{},\"below\":{}", crate::num::floor(need * 100.0 + 1.0) / 100.0, round((ends.0 - c.top).max(0.0) / c.upem * 100.0), round((c.bottom - ends.1).max(0.0) / c.upem * 100.0)));
    }
    if !thin.is_empty() {
        r.note("arabic_squeezed", &format!("\"letters\":{}", crate::json::list(thin.iter().map(|c| q(&String::from(char::from_u32(*c).unwrap_or(' ')))))));
    }
    if !p.lost.is_empty() { r.note("arabic_lost", &format!("\"count\":{}", p.lost.len())); }
    Ok(arabic::rules(&m))
}

const ON: [Tag; 6] = [*b"ccmp", *b"locl", *b"rlig", *b"calt", *b"liga", *b"clig"];
/// Reads the finished file again, like an editor would: which rows of signs are joined, and do they do the same as in their own font?
fn test(bytes: &[u8], compare: Option<(&Joined, BTreeMap<u16, u16>)>, b: &Build, r: &mut Report) -> Result<(), Fault> {
    let f = Font::open(alloc::sync::Arc::new(bytes.to_vec()), 0)?;
    let Some(rules) = Rules::read(&f) else { return fault("own_result_damaged", "") };
    let mut differ = Vec::new();
    for w in joined::rows() {
        let text: Vec<u32> = w.chars().map(|c| c as u32).collect();
        let Some(new) = shape::plain(&f, &rules, &text, &ON) else { continue };
        let first = shape::row(&f, &text).unwrap_or_default();
        let is = new.len() != first.len() || new.iter().zip(&first).any(|x| x.0.g != x.1.g);
        let total: f32 = new.iter().map(|i| f.adv(i.g as usize)).sum();
        if (total - text.len() as f32 * r.cell as f32).abs() > 1.0 {
            r.note("row_changes_width", &format!("\"row\":{}", q(w)));
        }
        if is { r.rows.push(w.into()); }
        if let Some((x, to)) = &compare {
            if x.without.iter().any(|o| w.contains(o.as_str())) { continue; }
            if let Some(old) = shape::plain(x.font, x.rules, &text, &[*b"rlig", *b"calt", *b"liga", *b"clig", *b"rclt"]) {
                let same = old.len() == new.len() && old.iter().zip(&new).all(|(o, n)| to.get(&o.g) == Some(&n.g));
                if !same && x.more.is_empty() { differ.push(q(w)); }
            }
        }
    }
    let _ = (b, GENERAL);
    if !differ.is_empty() { r.note("rows_differ", &format!("\"rows\":[{}]", differ.join(","))); }
    Ok(())
}
