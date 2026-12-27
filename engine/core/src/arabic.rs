//! Arabic for a font with cells. The letters are not taken as they are: an Arabic font for books has letters of many widths, and often
//! builds them from a body and dots. The engine sets each letter in its four forms with the rules of its own font, takes the finished shape,
//! and fits it into one or two cells so that the line between two letters always reaches the edge of the cell.
use crate::font::Font;
use crate::layout::{Lookup, Place, Sub};
use crate::outline::{Move, Outline};
use crate::place::Cell;
use crate::read::Tag;
use crate::shape::{place, row, swap, swap_some, Item, Rules};
use alloc::{vec, vec::Vec};

pub const SCRIPT: [Tag; 3] = [*b"arab", *b"DFLT", *b"dflt"];
/// The rules that make and place Arabic letters. A mix has only the new ones, never those of the letters' own font beside them.
pub const OWN: [Tag; 18] = [*b"ccmp", *b"locl", *b"stch", *b"isol", *b"fina", *b"fin2", *b"fin3", *b"medi", *b"med2", *b"init", *b"rlig", *b"rclt", *b"mset", *b"curs", *b"dist", *b"mark", *b"mkmk", *b"kern"];
/// The small signs over and under letters.
const MARKS: [u32; 13] = [0x64B, 0x64C, 0x64D, 0x64E, 0x64F, 0x650, 0x651, 0x652, 0x653, 0x654, 0x655, 0x656, 0x670];
const ALEFS: [u32; 4] = [0x622, 0x623, 0x625, 0x627];
const LAM: u32 = 0x644;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Join {
    None,
    /// Only to the letter before it.
    Right,
    Both,
}
pub fn join(c: u32) -> Join {
    match c {
        0x622..=0x625 | 0x627 | 0x629 | 0x62F..=0x632 | 0x648 | 0x671..=0x673 | 0x675..=0x677 | 0x688..=0x699 | 0x6C0 | 0x6C3..=0x6CB | 0x6CD | 0x6CF | 0x6D2 | 0x6D3 | 0x6D5 | 0x6EE | 0x6EF => Join::Right,
        0x759..=0x75B | 0x76B | 0x76C | 0x771 | 0x773 | 0x774 | 0x778 | 0x779 | 0x8AA..=0x8AC | 0x8AE | 0x8B1 | 0x8B2 | 0x8B9 => Join::Right,
        0x620 | 0x626 | 0x628 | 0x62A..=0x62E | 0x633..=0x63F | 0x641..=0x647 | 0x649 | 0x64A | 0x66E | 0x66F | 0x678..=0x687 | 0x69A..=0x6BF | 0x6C1 | 0x6C2 | 0x6CC | 0x6CE | 0x6D0 | 0x6D1 | 0x6FA..=0x6FC | 0x6FF => Join::Both,
        0x750..=0x77F | 0x8A0..=0x8AC | 0x8AF..=0x8C7 => Join::Both,
        _ => Join::None,
    }
}
pub fn is_mark(c: u32) -> bool {
    matches!(c, 0x610..=0x61A | 0x64B..=0x65F | 0x670 | 0x6D6..=0x6DC | 0x6DF..=0x6E4 | 0x6E7 | 0x6E8 | 0x6EA..=0x6ED | 0x8CA..=0x8E1 | 0x8E3..=0x8FF)
}
/// A finished shape in the units of its own font.
#[derive(Clone, Default)]
pub struct Shape {
    pub out: Outline,
    pub adv: f32,
    pub left: bool,
    pub right: bool,
    /// A letter that can grow into two cells. Not digits and signs.
    pub letter: bool,
    /// Where each mark sits; for "lam-alef" two rows.
    pub at: Vec<Vec<Option<Place>>>,
}
/// Everything that is worth keeping from an Arabic font: it does not depend on the cell, the size or the other fonts.
pub struct Plan {
    pub upem: f32,
    /// Character, and its forms: alone, end, middle, beginning.
    pub letters: Vec<(u32, [Option<Shape>; 4])>,
    /// "Lam-alef" for each alef: alone and at the end.
    pub pairs: Vec<(u32, [Shape; 2])>,
    pub marks: Vec<(u32, Outline, Place)>,
    /// A mark on another one: which, on which, how far.
    pub stack: Vec<(usize, usize, Place)>,
    /// Lower and upper edge of the line between two letters.
    pub bar: Option<(f32, f32)>,
    pub alef: f32,
    pub x_height: Option<f32>,
    /// Characters whose shape could not be built.
    pub lost: Vec<u32>,
}

struct Maker<'a> {
    f: &'a Font,
    r: Rules,
    first: Vec<u16>,
    forms: [Vec<u16>; 4],
    must: Vec<u16>,
    place: Vec<u16>,
    bold: f32,
}
impl Maker<'_> {
    /// Works through the steps of Arabic: parts, forms (for each item its own), joined pairs, places.
    fn set(&self, text: &[u32], form: &[usize]) -> Option<Vec<Item>> {
        let mut b = row(self.f, text)?;
        swap(&self.r, &self.first, &mut b);
        for (k, l) in self.forms.iter().enumerate() {
            swap_some(&self.r, l, &mut b, &|i| form.get(i.from as usize) == Some(&k));
        }
        swap(&self.r, &self.must, &mut b);
        place(self.f, &self.r, &self.place, &mut b, true);
        Some(b)
    }
    fn drawn(&self, b: &[Item]) -> Option<(Outline, f32)> {
        let mut o = Outline::default();
        for i in b {
            let mut g = self.f.outline(i.g as usize)?.tidy().clockwise();
            if self.bold > 0.0 {
                g = g.bolder(self.bold, self.bold * 0.6);
            }
            o.add(&g.moved(Move { dx: i.x, dy: i.y, ..Move::NONE }));
        }
        Some((o, b.iter().map(|i| i.adv).sum()))
    }
    fn shape(&self, text: &[u32], form: &[usize], left: bool, right: bool) -> Option<(Shape, Vec<Item>)> {
        let b = self.set(text, form)?;
        let (out, adv) = self.drawn(&b)?;
        Some((Shape { out, adv, left, right, letter: true, at: Vec::new() }, b))
    }
}

/// Letters that climb from one to the next (Nastaliq, Ruqaa) cannot stand in cells.
pub fn level(r: &Rules, upem: f32) -> bool {
    let mut e: Option<(f32, f32)> = None;
    for k in r.place.of(&SCRIPT, &[*b"curs"]) {
        for s in &r.place.lookups[k as usize].subs {
            if let Sub::Joints(v) = s {
                for y in v.iter().flat_map(|x| [x.1 .0, x.1 .1]).flatten().map(|p| p.1) {
                    let e = e.get_or_insert((y, y));
                    *e = (e.0.min(y), e.1.max(y));
                }
            }
        }
    }
    e.is_none_or(|(a, b)| b - a <= upem * 0.03)
}
/// `bold`: how much thicker, for a font that has no bold style.
pub fn plan(f: &Font, bold: f32) -> Result<Plan, &'static str> {
    let mut r = Rules::read(f).ok_or("layout_damaged")?;
    if r.kinds.kind.0.is_empty() {
        r.kinds.kind.0 = f.cmap.iter().filter(|(c, _)| is_mark(**c) || (0x300..0x370).contains(*c)).map(|(_, g)| (*g, 3)).collect();
        r.kinds.kind.0.sort_unstable();
        r.kinds.kind.0.dedup();
    }
    let l = |t: &[Tag]| r.swap.of(&SCRIPT, t);
    let forms = [l(&[*b"isol"]), l(&[*b"fina"]), l(&[*b"medi"]), l(&[*b"init"])];
    if forms[1].is_empty() || forms[2].is_empty() || forms[3].is_empty() {
        return Err("no_forms");
    }
    if !level(&r, f.upem) {
        return Err("letters_not_level");
    }
    let m = Maker { first: l(&[*b"ccmp", *b"locl"]), must: l(&[*b"rlig"]), place: r.place.of(&SCRIPT, &[*b"mark", *b"mkmk", *b"dist"]), forms, f, r, bold };
    let mut p = Plan { upem: f.upem, letters: vec![], pairs: vec![], marks: vec![], stack: vec![], bar: None, alef: f.top('\u{627}').unwrap_or(f.upem * 0.7), x_height: f.top('x'), lost: vec![] };
    if let Some(b) = f.glyph(0x640).and_then(|g| f.outline(g as usize)).and_then(|o| if bold > 0.0 { o.clockwise().bolder(bold, bold * 0.6).bounds() } else { o.bounds() }) {
        if b.h() < f.upem * 0.3 {
            p.bar = Some((b.y0, b.y1));
        }
    }
    let mut glyphs = Vec::new();
    for c in MARKS {
        let Some(b) = f.glyph(c).and_then(|_| m.set(&[c], &[9])) else { continue };
        if b.len() != 1 {
            continue;
        }
        let Some((o, _)) = m.drawn(&[Item { x: 0.0, y: 0.0, ..b[0] }]) else { continue };
        let Some(k) = o.bounds() else { continue };
        glyphs.push(b[0].g);
        p.marks.push((c, o, ((k.x0 + k.x1) / 2.0, 0.0)));
    }
    let above = |i: usize| p.marks[i].1.bounds().is_some_and(|b| b.y0 + b.y1 > 0.0);
    // Where a mark sits on a letter: set both together and look.
    let sits = |b: &[Item], o: &Outline, i: usize| -> Option<Place> {
        let mut t = b.to_vec();
        t.push(Item { g: glyphs[i], from: 99, ..Item::default() });
        place(f, &m.r, &m.place, &mut t, true);
        let k = *t.last()?;
        let (cx, _) = p.marks[i].2;
        if k.held() {
            return Some((k.x + cx, k.y));
        }
        // Its font does not say: over the middle, above or below everything.
        let (b, s) = (o.bounds()?, p.marks[i].1.bounds()?);
        let gap = f.upem * 0.05;
        Some(((b.x0 + b.x1) / 2.0, if above(i) { (b.y1 + gap - s.y0).max(0.0) } else { (b.y0 - gap - s.y1).min(0.0) }))
    };
    let mut letters = Vec::new();
    let mut lost = Vec::new();
    for (&c, _) in f.cmap.range(0x600..=0x8FF) {
        if is_mark(c) || (0x700..0x750).contains(&c) || (0x780..0x8A0).contains(&c) || (0x600..=0x605).contains(&c) || c == 0x61C || c == 0x6DD {
            continue;
        }
        let j = join(c);
        let mut v: [Option<Shape>; 4] = [None, None, None, None];
        for (k, (left, right)) in [(false, false), (false, true), (true, true), (true, false)].into_iter().enumerate() {
            if (k == 1 && j == Join::None) || (k > 1 && j != Join::Both) || (c == 0x640 && k > 0) {
                continue;
            }
            match m.shape(&[c], &[k], left, right) {
                Some((mut s, b)) => {
                    s.letter = j != Join::None || c == 0x640;
                    if c == 0x640 { (s.left, s.right) = (true, true); }
                    if j != Join::None || c == 0x640 || c == 0x621 {
                        s.at.push((0..glyphs.len()).map(|i| sits(&b, &s.out, i)).collect());
                    }
                    v[k] = Some(s);
                }
                None => lost.push(c),
            }
        }
        if v[0].is_some() {
            letters.push((c, v));
        }
    }
    let mut pairs = Vec::new();
    for a in ALEFS {
        let one = |form: usize| -> Option<Shape> {
            let (mut s, b) = m.shape(&[LAM, a], &[form, 1], false, form == 2)?;
            // One shape for both letters, or two shapes side by side: both are fine, the engine makes one glyph of them.
            let start = b.len();
            for text in [[LAM, 0, a], [LAM, a, 0]] {
                s.at.push((0..glyphs.len()).map(|i| {
                    let t: Vec<u32> = text.iter().map(|c| if *c == 0 { p.marks[i].0 } else { *c }).collect();
                    let at = text.iter().position(|c| *c == 0)?;
                    let mut fm = [form, 1, 1];
                    fm[at] = 9;
                    if at == 2 { fm[1] = 1; }
                    let q = m.set(&t, &fm)?;
                    if q.len() != start + 1 { return None; }
                    let k = q.iter().find(|x| x.from as usize == at && m.r.kinds.kind.of(x.g) == 3)?;
                    if k.held() { Some((k.x + p.marks[i].2 .0, k.y)) } else { sits(&b, &s.out, i) }
                }).collect());
            }
            Some(s)
        };
        if let (Some(_), Some(x), Some(y)) = (f.glyph(a), one(3), one(2)) {
            pairs.push((a, [x, y]));
        }
    }
    let mut stack = Vec::new();
    if let Some(beh) = f.glyph(0x628).and_then(|_| m.set(&[0x628], &[0])) {
        for i in 0..glyphs.len() {
            for k in 0..glyphs.len() {
                let mut t = beh.clone();
                t.push(Item { g: glyphs[k], from: 98, ..Item::default() });
                t.push(Item { g: glyphs[i], from: 99, ..Item::default() });
                place(f, &m.r, &m.place, &mut t, true);
                let (b, a) = (t[t.len() - 2], t[t.len() - 1]);
                if a.held() && b.held() && above(i) == above(k) {
                    stack.push((i, k, (a.x - b.x + p.marks[i].2 .0, a.y - b.y)));
                }
            }
        }
    }
    (p.letters, p.pairs, p.stack, p.lost) = (letters, pairs, stack, lost);
    if p.letters.iter().filter(|l| (0x620..0x64B).contains(&l.0)).count() < 28 {
        return Err("no_arabic");
    }
    Ok(p)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wide {
    One,
    /// Two cells for letters that would be squeezed a lot.
    Auto,
    Two,
}
/// From where to where a shape counts. A free side keeps a little air, a joined side ends at the edge.
fn span(s: &Shape, cell: f32, size: f32) -> Option<(f32, f32)> {
    let b = s.out.bounds()?;
    let air = |natural: f32| crate::num::between(natural * size, cell * 0.03, cell * 0.09) / size;
    Some((if s.left { 0.0 } else { b.x0 - air(b.x0) }, if s.right { s.adv } else { b.x1 + air(s.adv - b.x1) }))
}
/// How many cells a letter needs.
pub fn cells(s: &Shape, cell: f32, size: f32, wide: Wide) -> f32 {
    let w = span(s, cell, size).map_or(0.0, |(l, r)| r - l);
    if s.letter && (wide == Wide::Two || wide == Wide::Auto && w * size > cell * 1.4) { 2.0 } else { 1.0 }
}
/// Puts one shape into its cells. Gives back the outline, how many cells it got, the move, and how much narrower it became.
pub fn fit(s: &Shape, bar: Option<(f32, f32)>, c: Cell, size: f32, up: f32, n: f32) -> (Outline, f32, Move, f32) {
    let Some((l, r)) = span(s, c.w, size) else { return (Outline::default(), 1.0, Move::NONE, 1.0) };
    let w = (r - l).max(1.0);
    let room = c.w * n;
    let sx = (room / w).min(size * 1.12);
    let slack = (room - w * sx).max(0.0);
    let at = match (s.left, s.right) { (true, true) | (false, false) => 0.5, (true, false) => 0.72, (false, true) => 0.28 };
    let m = Move { sx, sy: size, skew: 0.0, dx: slack * at - l * sx, dy: up };
    let mut o = s.out.moved(m);
    if let Some((y0, y1)) = bar {
        // The bar also covers the end of the letter's own line: some fonts cut it off at an angle, and two angles of different width leave a slit.
        let (y0, y1, over, on) = (y0 * size + up, y1 * size + up, c.w * 0.02, c.w * 0.07);
        let (a, z) = (slack * at, room - slack * (1.0 - at));
        if s.left {
            o.rect(-over, y0, a + on, y1);
        }
        if s.right {
            o.rect(z - on, y0, room + over, y1);
        }
    }
    (o, n, m, sx / size)
}
/// The old characters for finished forms (FE70 to FEFC and the Persian ones): terminals without rules for Arabic use them.
/// Each: the letter, the first code; the order of the forms is alone, end, beginning, middle.
pub const OLD_FORMS: [(u32, u32); 42] = [
    (0x621, 0xFE80), (0x622, 0xFE81), (0x623, 0xFE83), (0x624, 0xFE85), (0x625, 0xFE87), (0x626, 0xFE89), (0x627, 0xFE8D), (0x628, 0xFE8F), (0x629, 0xFE93), (0x62A, 0xFE95), (0x62B, 0xFE99), (0x62C, 0xFE9D),
    (0x62D, 0xFEA1), (0x62E, 0xFEA5), (0x62F, 0xFEA9), (0x630, 0xFEAB), (0x631, 0xFEAD), (0x632, 0xFEAF), (0x633, 0xFEB1), (0x634, 0xFEB5), (0x635, 0xFEB9), (0x636, 0xFEBD), (0x637, 0xFEC1), (0x638, 0xFEC5),
    (0x639, 0xFEC9), (0x63A, 0xFECD), (0x641, 0xFED1), (0x642, 0xFED5), (0x643, 0xFED9), (0x644, 0xFEDD), (0x645, 0xFEE1), (0x646, 0xFEE5), (0x647, 0xFEE9), (0x648, 0xFEED), (0x649, 0xFEEF), (0x64A, 0xFEF1),
    (0x67E, 0xFB56), (0x686, 0xFB7A), (0x698, 0xFB8A), (0x6A9, 0xFB8E), (0x6AF, 0xFB92), (0x6CC, 0xFBFC),
];
pub const OLD_PAIRS: [(u32, u32); 4] = [(0x622, 0xFEF5), (0x623, 0xFEF7), (0x625, 0xFEF9), (0x627, 0xFEFB)];

/// The new glyphs of each letter, for the rules: alone, end, middle, beginning.
#[derive(Default)]
pub struct Made {
    pub letters: Vec<(u32, [Option<u16>; 4])>,
    pub pairs: Vec<(u32, [u16; 2])>,
    pub marks: Vec<(u16, Place)>,
    /// For each new glyph with marks: its points, already in the new font.
    pub points: Vec<(u16, Vec<Vec<Option<Place>>>)>,
    pub stack: Vec<(usize, usize, Place)>,
}
/// The rules of the new font: end, middle, beginning, lam-alef; then marks on letters, on lam-alef, on marks.
pub fn rules(m: &Made) -> (Vec<(Tag, Lookup)>, Vec<(Tag, Lookup)>) {
    let mut out = Vec::new();
    for (k, tag) in [(1, *b"fina"), (2, *b"medi"), (3, *b"init")] {
        let mut v: Vec<(u16, u16)> = m.letters.iter().filter_map(|l| Some((l.1[0]?, l.1[k]?))).filter(|x| x.0 != x.1).collect();
        v.sort_unstable();
        v.dedup_by_key(|x| x.0);
        out.push((tag, Lookup { kind: 1, subs: vec![Sub::Single(v)], ..Lookup::default() }));
    }
    let form = |c: u32, k: usize| m.letters.iter().find(|l| l.0 == c).and_then(|l| l.1[k]);
    let mut sets: Vec<(u16, Vec<(Vec<u16>, u16)>)> = Vec::new();
    for (k, i) in [(3, 0), (2, 1)] {
        let row: Vec<(Vec<u16>, u16)> = m.pairs.iter().filter_map(|p| Some((vec![form(p.0, 1)?], p.1[i]))).collect();
        if let (Some(lam), false) = (form(LAM, k), row.is_empty()) {
            sets.push((lam, row));
        }
    }
    sets.sort();
    if !sets.is_empty() {
        out.push((*b"rlig", Lookup { kind: 4, flag: 9, subs: vec![Sub::Ligature(sets)], ..Lookup::default() }));
    }
    let mut places = Vec::new();
    let mut marks: Vec<(u16, (u16, Place))> = m.marks.iter().enumerate().map(|(i, x)| (x.0, (i as u16, x.1))).collect();
    marks.sort_by_key(|x| x.0);
    if marks.is_empty() {
        return (out, places);
    }
    let mut p = m.points.clone();
    p.sort_by_key(|x| x.0);
    p.dedup_by_key(|x| x.0);
    let (one, two): (Vec<_>, Vec<_>) = p.into_iter().partition(|x| x.1.len() < 2);
    for (kind, v) in [(4, one), (5, two)] {
        if !v.is_empty() {
            let subs = v.chunks(80).map(|c| Sub::Marks { marks: marks.clone(), bases: c.to_vec(), to_mark: false }).collect();
            places.push((*b"mark", Lookup { kind, flag: 1, subs, ..Lookup::default() }));
        }
    }
    let mut on: Vec<(u16, Vec<Vec<Option<Place>>>)> = Vec::new();
    for (k, x) in m.marks.iter().enumerate() {
        let row: Vec<Option<Place>> = (0..m.marks.len()).map(|i| m.stack.iter().find(|s| s.0 == i && s.1 == k).map(|s| s.2)).collect();
        if row.iter().any(|r| r.is_some()) {
            on.push((x.0, vec![row]));
        }
    }
    on.sort_by_key(|x| x.0);
    if !on.is_empty() {
        places.push((*b"mkmk", Lookup { kind: 6, flag: 1, subs: vec![Sub::Marks { marks, bases: on, to_mark: true }], ..Lookup::default() }));
    }
    (out, places)
}
