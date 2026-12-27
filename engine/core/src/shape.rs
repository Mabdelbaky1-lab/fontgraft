//! A small typesetter: it does with a row of glyphs what an editor does. The engine uses it to build Arabic letters from their parts
//! and to test its own result: does "=>" become one arrow in the new font?
use crate::font::Font;
use crate::layout::{Classes, Kinds, Layout, Lookup, Rule, Sub};
use crate::read::Tag;
use alloc::{vec, vec::Vec};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Item {
    pub g: u16,
    /// The number of the character that it came from.
    pub from: u16,
    pub x: f32,
    pub y: f32,
    pub adv: f32,
    /// Is it held by another one? Then x and y count from that one.
    pub(crate) to: Option<u16>,
    /// Ligature: how many parts; mark: on which part it sits.
    pub(crate) parts: u8,
    pub(crate) lig: u8,
}
/// The rules of one font, ready to work.
pub struct Rules {
    pub swap: Layout,
    pub place: Layout,
    pub kinds: Kinds,
}
impl Rules {
    pub fn read(f: &Font) -> Option<Rules> {
        Some(Rules { swap: Layout::read(f, false)?, place: Layout::read(f, true)?, kinds: Kinds::read(f)? })
    }
}
struct Work<'a> {
    list: &'a [Lookup],
    kinds: &'a Kinds,
    left: u32,
    ligs: u8,
    log: Vec<Fired>,
}
/// Which rule worked: lookup, part, row of the part, rule in the row.
pub type Fired = (u16, u16, u16, u16);
const DEEP: u8 = 8;

impl Work<'_> {
    fn skip(&self, l: &Lookup, g: u16) -> bool {
        let k = self.kinds.kind.of(g);
        match k {
            1 if l.flag & 2 != 0 => true,
            2 if l.flag & 4 != 0 => true,
            3 => l.flag & 8 != 0 || l.filter.is_some_and(|s| !self.kinds.sets.get(s as usize).is_some_and(|s| s.binary_search(&g).is_ok())) || (l.flag >> 8 != 0 && l.flag >> 8 != self.kinds.attach.of(g)),
            _ => false,
        }
    }
    fn next(&self, l: &Lookup, b: &[Item], mut i: usize) -> Option<usize> {
        loop {
            i += 1;
            if i >= b.len() { return None; }
            if !self.skip(l, b[i].g) { return Some(i); }
        }
    }
    fn before(&self, l: &Lookup, b: &[Item], mut i: usize) -> Option<usize> {
        loop {
            i = i.checked_sub(1)?;
            if !self.skip(l, b[i].g) { return Some(i); }
        }
    }
    /// Does the text around place `i` fit? Gives back the places of the input.
    fn fits(&self, l: &Lookup, b: &[Item], i: usize, back: usize, input: usize, ahead: usize, ok: &dyn Fn(u8, usize, u16) -> bool) -> Option<Vec<usize>> {
        let mut at = vec![i];
        let mut p = i;
        for k in 0..input {
            p = self.next(l, b, p)?;
            if !ok(1, k, b[p].g) { return None; }
            at.push(p);
        }
        for k in 0..ahead {
            p = self.next(l, b, p)?;
            if !ok(2, k, b[p].g) { return None; }
        }
        p = i;
        for k in 0..back {
            p = self.before(l, b, p)?;
            if !ok(0, k, b[p].g) { return None; }
        }
        Some(at)
    }
    fn context(&self, l: &Lookup, s: &Sub, b: &[Item], i: usize) -> Option<(Vec<usize>, Vec<(u16, u16)>, (u16, u16))> {
        let g = b[i].g;
        let try_rules = |row: usize, rules: &[Rule], c: Option<[&Classes; 3]>| rules.iter().enumerate().find_map(|(n, r)| {
            let ok = |w: u8, k: usize, g: u16| { let row = [&r.back, &r.input, &r.ahead][w as usize]; row[k] == c.map_or(g, |c| c[w as usize].of(g)) };
            self.fits(l, b, i, r.back.len(), r.input.len(), r.ahead.len(), &ok).map(|at| (at, r.acts.clone(), (row as u16, n as u16)))
        });
        match s {
            Sub::Rules(v) => { let k = v.binary_search_by_key(&g, |x| x.0).ok()?; try_rules(k, &v[k].1, None) }
            Sub::Classed { cover, back, input, ahead, sets } => {
                cover.binary_search(&g).ok()?;
                let k = input.of(g) as usize;
                try_rules(k, sets.get(k)?, Some([back, input, ahead]))
            }
            Sub::Covers { back, input, ahead, acts } => {
                input[0].binary_search(&g).ok()?;
                let ok = |w: u8, k: usize, g: u16| [&back[..], &input[1..], &ahead[..]][w as usize][k].binary_search(&g).is_ok();
                self.fits(l, b, i, back.len(), input.len() - 1, ahead.len(), &ok).map(|at| (at, acts.clone(), (0, 0)))
            }
            _ => None,
        }
    }
    /// Tries one lookup at one place. Gives back where to go on.
    fn one(&mut self, n: usize, b: &mut Vec<Item>, i: usize, deep: u8, alt: usize) -> Option<usize> {
        self.left = self.left.checked_sub(1)?;
        let list = self.list;
        let l = list.get(n)?;
        if deep > DEEP || i >= b.len() || self.skip(l, b[i].g) {
            return None;
        }
        let g = b[i].g;
        fn row<T>(v: &[(u16, T)], g: u16) -> Option<&T> {
            v.binary_search_by_key(&g, |x| x.0).ok().map(|i| &v[i].1)
        }
        for (si, s) in l.subs.iter().enumerate() {
            match s {
                Sub::Single(v) => if let Some(x) = row(v, g) { b[i].g = *x; return Some(i + 1); },
                Sub::Alternate(v) => if let Some(x) = row(v, g).and_then(|v| v.get(alt)) { b[i].g = *x; return Some(i + 1); },
                Sub::Multiple(v) => if let Some(x) = row(v, g) {
                    let old = b[i];
                    b.splice(i..=i, x.iter().map(|g| Item { g: *g, parts: 0, ..old }));
                    return Some(i + x.len());
                },
                Sub::Ligature(v) => if let Some(set) = row(v, g) {
                    for (li, (more, lig)) in set.iter().enumerate() {
                        let Some(at) = self.fits(l, b, i, 0, more.len(), 0, &|_, k, g| more[k] == g) else { continue };
                        self.ligs = self.ligs.wrapping_add(1);
                        if deep == 0 { self.log.push((n as u16, si as u16, v.partition_point(|x| x.0 < g) as u16, li as u16)); }
                        // Marks between the parts remember on which part they sit.
                        if self.kinds.kind.of(g) != 3 {
                            for (k, w) in at.windows(2).enumerate() {
                                (w[0] + 1..w[1]).for_each(|m| { b[m].lig = self.ligs; b[m].parts = k as u8 + 1 });
                            }
                            let mut m = at[at.len() - 1] + 1;
                            while m < b.len() && self.kinds.kind.of(b[m].g) == 3 {
                                b[m].lig = self.ligs;
                                b[m].parts = at.len() as u8;
                                m += 1;
                            }
                            b[i].parts = at.len() as u8;
                            b[i].lig = self.ligs;
                        }
                        b[i].g = *lig;
                        at[1..].iter().rev().for_each(|k| { b.remove(*k); });
                        return Some(i + 1);
                    }
                },
                Sub::Rules(_) | Sub::Classed { .. } | Sub::Covers { .. } => if let Some((mut at, acts, which)) = self.context(l, s, b, i) {
                    if deep == 0 && !acts.is_empty() { self.log.push((n as u16, si as u16, which.0, which.1)); }
                    let mut end = at[at.len() - 1] + 1;
                    for (k, n) in acts {
                        let (Some(&p), before) = (at.get(k as usize), b.len()) else { continue };
                        if self.one(n as usize, b, p, deep + 1, 0).is_none() { continue; }
                        let (now, k) = (b.len(), k as usize);
                        if now > before {
                            let d = now - before;
                            at[k + 1..].iter_mut().for_each(|x| *x += d);
                            (1..=d).rev().for_each(|x| at.insert(k + 1, p + x));
                            end += d;
                        } else if now < before {
                            let d = before - now;
                            let last = (k + 1 + d).min(at.len());
                            at.drain(k + 1..last);
                            at[k + 1..].iter_mut().for_each(|x| *x = x.saturating_sub(d));
                            end = end.saturating_sub(d);
                        }
                    }
                    return Some(end.max(i + 1));
                },
                Sub::Reverse { .. } => {}
                Sub::Shift(v) => if let Some(x) = row(v, g) { b[i].x += x[0]; b[i].y += x[1]; b[i].adv += x[2]; return Some(i + 1); },
                Sub::Marks { marks, bases, to_mark } => if let Some((class, own)) = row(marks, g) {
                    let base = if *to_mark {
                        self.before(l, b, i).filter(|j| b[*j].lig == b[i].lig && (b[*j].parts == b[i].parts || b[i].lig == 0))
                    } else {
                        (0..i).rev().find(|j| self.kinds.kind.of(b[*j].g) != 3)
                    };
                    let Some(j) = base else { continue };
                    let Some(rows) = row(bases, b[j].g) else { continue };
                    let part = if rows.len() < 2 { 0 } else if b[i].lig == b[j].lig && b[i].parts > 0 { (b[i].parts as usize).min(rows.len()) - 1 } else { rows.len() - 1 };
                    let Some(Some(p)) = rows.get(part).and_then(|r| r.get(*class as usize)) else { continue };
                    b[i].x = p.0 - own.0;
                    b[i].y = p.1 - own.1;
                    b[i].to = Some(j as u16);
                    return Some(i + 1);
                },
                Sub::Joints(_) | Sub::Other => {}
            }
        }
        None
    }
    fn all(&mut self, n: usize, b: &mut Vec<Item>, alt: usize) {
        let list = self.list;
        if let Some(l) = list.get(n) {
            if l.kind == 8 && l.subs.iter().all(|s| matches!(s, Sub::Reverse { .. })) {
                for i in (0..b.len()).rev() {
                    for s in &l.subs {
                        let Sub::Reverse { back, ahead, map } = s else { continue };
                        let Ok(k) = map.binary_search_by_key(&b[i].g, |x| x.0) else { continue };
                        let ok = |w: u8, k: usize, g: u16| if w == 0 { back[k].binary_search(&g).is_ok() } else { ahead[k].binary_search(&g).is_ok() };
                        if !self.skip(l, b[i].g) && self.fits(l, b, i, back.len(), 0, ahead.len(), &ok).is_some() {
                            b[i].g = map[k].1;
                            break;
                        }
                    }
                }
                return;
            }
        }
        let mut i = 0;
        while i < b.len() && b.len() < 4096 && self.left > 0 {
            i = self.one(n, b, i, 0, alt).unwrap_or(i + 1);
        }
    }
}

/// A row of glyphs for some characters. `None`: the font has not all of them.
pub fn row(f: &Font, text: &[u32]) -> Option<Vec<Item>> {
    text.iter().enumerate().map(|(i, c)| Some(Item { g: f.glyph(*c)?, from: i as u16, ..Item::default() })).collect()
}
/// Works through the lookups of one step.
pub fn swap(r: &Rules, lookups: &[u16], b: &mut Vec<Item>) {
    let mut w = Work { list: &r.swap.lookups, kinds: &r.kinds, left: 60_000, ligs: 0, log: Vec::new() };
    w.ligs = b.iter().map(|x| x.lig).max().unwrap_or(0);
    lookups.iter().for_each(|l| w.all(*l as usize, b, 0));
}
/// The same, and tells which rules worked.
pub fn swap_log(r: &Rules, lookups: &[u16], b: &mut Vec<Item>) -> Vec<Fired> {
    let mut w = Work { list: &r.swap.lookups, kinds: &r.kinds, left: 60_000, ligs: 0, log: Vec::new() };
    lookups.iter().for_each(|l| w.all(*l as usize, b, 0));
    w.log
}
/// Only for the glyphs that `pick` names: the forms at the beginning, in the middle and at the end of a word.
pub fn swap_some(r: &Rules, lookups: &[u16], b: &mut Vec<Item>, pick: &dyn Fn(&Item) -> bool) {
    let mut w = Work { list: &r.swap.lookups, kinds: &r.kinds, left: 60_000, ligs: 0, log: Vec::new() };
    w.ligs = b.iter().map(|x| x.lig).max().unwrap_or(0);
    for l in lookups {
        let mut i = 0;
        while i < b.len() && b.len() < 4096 {
            i = if pick(&b[i]) { w.one(*l as usize, b, i, 0, 0).unwrap_or(i + 1) } else { i + 1 };
        }
    }
}
/// Puts everything at its place: x and y of each item then count from the start of the row. `rtl`: the first item stands on the right.
pub fn place(f: &Font, r: &Rules, lookups: &[u16], b: &mut Vec<Item>, rtl: bool) {
    for i in b.iter_mut() {
        i.adv = if r.kinds.kind.of(i.g) == 3 { 0.0 } else { f.adv(i.g as usize) };
        (i.x, i.y, i.to) = (0.0, 0.0, None);
    }
    let mut w = Work { list: &r.place.lookups, kinds: &r.kinds, left: 60_000, ligs: 0, log: Vec::new() };
    lookups.iter().for_each(|l| w.all(*l as usize, b, 0));
    let total: f32 = b.iter().map(|i| i.adv).sum();
    let mut pen = if rtl { total } else { 0.0 };
    for i in 0..b.len() {
        if rtl { pen -= b[i].adv; }
        match b[i].to {
            Some(j) if (j as usize) < i => { let q = b[j as usize]; b[i].x += q.x; b[i].y += q.y; }
            _ => b[i].x += pen,
        }
        if !rtl { pen += b[i].adv; }
    }
}
pub const GENERAL: [Tag; 3] = [*b"latn", *b"DFLT", *b"dflt"];
/// What an editor does with signs and Latin letters.
pub fn plain(f: &Font, r: &Rules, text: &[u32], features: &[Tag]) -> Option<Vec<Item>> {
    let mut b = row(f, text)?;
    swap(r, &r.swap.of(&GENERAL, features), &mut b);
    Some(b)
}
impl Item {
    /// Is this a mark that sits on something?
    pub fn held(&self) -> bool {
        self.to.is_some()
    }
}
