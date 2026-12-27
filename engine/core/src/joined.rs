//! Joined signs (=> drawn as one arrow): takes the rules `calt` and `liga` of another font together with the glyphs that they make.
//! Characters keep the glyph of the new font; only what the rules produce is taken over. Rules that change letters or digits stay behind.
use crate::font::Font;
use crate::layout::{Classes, Lookup, Rule, Sub};
use crate::read::Tag;
use crate::shape::{Rules, GENERAL};
use alloc::{collections::{BTreeMap, BTreeSet}, vec, vec::Vec};

pub struct Taken {
    /// Glyphs of the other font that the new one needs, in order.
    pub glyphs: Vec<u16>,
    pub lookups: Vec<Lookup>,
    /// Which feature starts which lookups (counted from 0 in `lookups`).
    pub features: Vec<(Tag, Vec<u16>)>,
    /// Rules for letters and digits that were left out.
    pub letters: usize,
}

struct Walk<'a> {
    l: &'a [Lookup],
    /// Every glyph that can appear, and whether it comes from a letter or digit.
    seen: BTreeMap<u16, bool>,
    made: BTreeSet<u16>,
    grown: bool,
    left: usize,
    letters: BTreeSet<(u16, u16)>,
}
impl Walk<'_> {
    fn has(&self, g: u16) -> bool {
        self.seen.contains_key(&g)
    }
    fn sign(&self, g: u16) -> bool {
        self.seen.get(&g) == Some(&false)
    }
    fn put(&mut self, g: u16) {
        // A glyph that is also a letter by itself stays one.
        if !self.seen.contains_key(&g) {
            self.seen.insert(g, false);
            self.grown = true;
        }
        self.made.insert(g);
    }
    fn any(&self, v: &[u16]) -> bool {
        v.iter().any(|g| self.has(*g))
    }
    /// Goes through one lookup. `only`: the glyphs that can stand at this place.
    fn go(&mut self, n: u16, only: Option<&BTreeSet<u16>>, deep: u8) {
        if deep > 6 || self.left == 0 {
            return;
        }
        self.left -= 1;
        let l = self.l;
        let Some(l) = l.get(n as usize) else { return };
        let on = |w: &Self, g: u16| w.has(g) && only.is_none_or(|o| o.contains(&g));
        for s in &l.subs {
            match s {
                Sub::Single(v) | Sub::Reverse { map: v, .. } => for (g, x) in v {
                    if !on(self, *g) { continue; }
                    if self.sign(*g) { self.put(*x) } else { self.letters.insert((n, *g)); }
                },
                Sub::Multiple(v) => for (g, x) in v {
                    if !on(self, *g) { continue; }
                    if self.sign(*g) { x.iter().for_each(|x| self.put(*x)) } else { self.letters.insert((n, *g)); }
                },
                Sub::Alternate(v) => for (g, x) in v {
                    if on(self, *g) && self.sign(*g) { x.first().into_iter().for_each(|x| self.put(*x)) }
                },
                Sub::Ligature(v) => for (g, set) in v {
                    if !on(self, *g) { continue; }
                    for (more, lig) in set {
                        if !more.iter().all(|g| self.has(*g)) { continue; }
                        if self.sign(*g) && more.iter().all(|g| self.sign(*g)) { self.put(*lig) } else { self.letters.insert((n, *g)); }
                    }
                },
                Sub::Rules(v) => for (g, rules) in v {
                    if !on(self, *g) { continue; }
                    for r in rules {
                        if self.any_all(&r.back) && self.any_all(&r.input) && self.any_all(&r.ahead) {
                            let at = |k: usize| BTreeSet::from([if k == 0 { *g } else { r.input[k - 1] }]);
                            self.acts(&r.acts, &at, deep);
                        }
                    }
                },
                Sub::Classed { cover, back, input, ahead, sets } => {
                    let all: Vec<u16> = self.seen.keys().copied().collect();
                    let group = |c: &Classes, k: u16| -> BTreeSet<u16> { all.iter().copied().filter(|g| c.of(*g) == k).collect() };
                    let mut known: BTreeMap<(u8, u16), BTreeSet<u16>> = BTreeMap::new();
                    for (k, rules) in sets.iter().enumerate() {
                        let first: BTreeSet<u16> = cover.iter().copied().filter(|g| on(self, *g) && input.of(*g) == k as u16).collect();
                        if first.is_empty() { continue; }
                        for r in rules {
                            let ok = [(0u8, back, &r.back), (1, input, &r.input), (2, ahead, &r.ahead)].iter().all(|(w, c, row)| row.iter().all(|k| !known.entry((*w, *k)).or_insert_with(|| group(c, *k)).is_empty()));
                            if ok {
                                let at = |i: usize| if i == 0 { first.clone() } else { known.get(&(1, r.input[i - 1])).cloned().unwrap_or_default() };
                                self.acts(&r.acts, &at, deep);
                            }
                        }
                    }
                }
                Sub::Covers { back, input, ahead, acts } => {
                    if input[0].iter().any(|g| on(self, *g)) && back.iter().chain(&input[1..]).chain(ahead).all(|c| self.any(c)) {
                        let seen: BTreeSet<u16> = self.seen.keys().copied().collect();
                        let at = |k: usize| input[k].iter().copied().filter(|g| seen.contains(g) && (k > 0 || only.is_none_or(|o| o.contains(g)))).collect();
                        self.acts(acts, &at, deep);
                    }
                }
                _ => {}
            }
        }
    }
    fn any_all(&self, v: &[u16]) -> bool {
        v.iter().all(|g| self.has(*g))
    }
    fn acts(&mut self, acts: &[(u16, u16)], at: &dyn Fn(usize) -> BTreeSet<u16>, deep: u8) {
        for (i, (k, n)) in acts.iter().enumerate() {
            // A place that was changed before can hold anything.
            let again = acts[..i].iter().any(|a| a.0 == *k) || acts[..i].iter().any(|a| self.l.get(a.1 as usize).is_some_and(|l| l.kind == 4 || l.kind == 2));
            if again { self.go(*n, None, deep + 1) } else { self.go(*n, Some(&at(*k as usize)), deep + 1) }
        }
    }
}

/// `to`: which glyph of the new font a character has. `more`: further features to switch on for good.
/// `None`: the rules are too tangled to follow.
pub fn take(f: &Font, r: &Rules, chars: &BTreeMap<u32, u16>, more: &[Tag], first_new: u16) -> Option<(Taken, BTreeMap<u16, u16>)> {
    let list = &r.swap.lookups;
    let mut features: Vec<(Tag, Vec<u16>)> = Vec::new();
    for t in [*b"calt", *b"liga", *b"clig", *b"rclt"].iter().chain(more) {
        let v = if more.contains(t) { r.swap.feature(t) } else { r.swap.of(&GENERAL, &[*t]) };
        if !v.is_empty() {
            let tag = if more.contains(t) { *b"calt" } else { *t };
            match features.iter_mut().find(|x| x.0 == tag) { Some(x) => x.1.extend(v), None => features.push((tag, v)) }
        }
    }
    let mut w = Walk { l: list, seen: BTreeMap::new(), made: BTreeSet::new(), grown: false, left: 400_000, letters: BTreeSet::new() };
    let mut to: BTreeMap<u16, u16> = BTreeMap::new();
    for (&c, &g) in f.cmap.iter() {
        if let Some(&b) = chars.get(&c) {
            let letter = char::from_u32(c).is_some_and(|c| c.is_alphanumeric());
            if let alloc::collections::btree_map::Entry::Vacant(e) = to.entry(g) {
                e.insert(b);
                w.seen.insert(g, letter);
            }
        }
    }
    for _ in 0..12 {
        w.grown = false;
        for (_, v) in &features {
            v.iter().for_each(|n| w.go(*n, None, 0));
        }
        if !w.grown {
            break;
        }
    }
    if w.left == 0 || w.grown {
        return None;
    }
    let glyphs: Vec<u16> = w.made.iter().copied().filter(|g| !to.contains_key(g)).collect();
    for (i, g) in glyphs.iter().enumerate() {
        to.insert(*g, first_new.checked_add(i as u16)?);
    }
    // Which lookups are needed, also those that others call.
    let mut need: BTreeSet<u16> = features.iter().flat_map(|x| x.1.iter().copied()).collect();
    loop {
        let more: BTreeSet<u16> = need.iter().flat_map(|n| called(&list[*n as usize])).filter(|n| !need.contains(n)).collect();
        if more.is_empty() { break; }
        need.extend(more);
    }
    let mut new: BTreeMap<u16, Lookup> = need.iter().map(|n| (*n, turn(&list[*n as usize], &w, &to))).collect();
    // A lookup without content disappears, and so do the rules that only called it.
    loop {
        let empty: Vec<u16> = new.iter().filter(|x| x.1.subs.is_empty()).map(|x| *x.0).collect();
        if empty.is_empty() { break; }
        empty.iter().for_each(|n| { new.remove(n); });
        new.values_mut().for_each(|l| prune(l, &empty));
    }
    let number: BTreeMap<u16, u16> = new.keys().enumerate().map(|(i, n)| (*n, i as u16)).collect();
    let mut lookups: Vec<Lookup> = new.into_values().collect();
    for l in &mut lookups {
        each_act(l, &mut |a| a.iter_mut().for_each(|a| a.1 = number[&a.1]));
    }
    let features = features.into_iter().map(|(t, v)| { let mut v: Vec<u16> = v.iter().filter_map(|n| number.get(n).copied()).collect(); v.sort_unstable(); v.dedup(); (t, v) }).filter(|x| !x.1.is_empty()).collect();
    Some((Taken { glyphs, lookups, features, letters: w.letters.len() }, to))
}
fn called(l: &Lookup) -> Vec<u16> {
    let mut l = l.clone();
    let mut v = Vec::new();
    each_act(&mut l, &mut |a| v.extend(a.iter().map(|a| a.1)));
    v
}
fn each_act(l: &mut Lookup, f: &mut dyn FnMut(&mut Vec<(u16, u16)>)) {
    for s in &mut l.subs {
        match s {
            Sub::Rules(v) => v.iter_mut().for_each(|x| x.1.iter_mut().for_each(|r| f(&mut r.acts))),
            Sub::Classed { sets, .. } => sets.iter_mut().for_each(|x| x.iter_mut().for_each(|r| f(&mut r.acts))),
            Sub::Covers { acts, .. } => f(acts),
            _ => {}
        }
    }
}
fn prune(l: &mut Lookup, gone: &[u16]) {
    // A rule without acts from the start says "here nothing happens" and stays; one that lost all of them goes.
    let keep = |a: &mut Vec<(u16, u16)>| { let had = !a.is_empty(); a.retain(|a| !gone.contains(&a.1)); !had || !a.is_empty() };
    l.subs.retain_mut(|s| match s {
        Sub::Rules(v) => { v.iter_mut().for_each(|x| x.1.retain_mut(|r| keep(&mut r.acts))); v.retain(|x| !x.1.is_empty()); !v.is_empty() }
        Sub::Classed { sets, .. } => { sets.iter_mut().for_each(|x| x.retain_mut(|r| keep(&mut r.acts))); sets.iter().any(|s| !s.is_empty()) }
        Sub::Covers { acts, .. } => keep(acts),
        _ => true,
    });
}
/// The same lookup with the glyphs of the new font.
fn turn(l: &Lookup, w: &Walk, to: &BTreeMap<u16, u16>) -> Lookup {
    let map = |g: &u16| if w.has(*g) { to.get(g).copied() } else { None };
    let row = |v: &Vec<u16>| -> Option<Vec<u16>> { v.iter().map(map).collect() };
    let set = |v: &Vec<u16>| -> Vec<u16> { let mut o: Vec<u16> = v.iter().filter_map(map).collect(); o.sort_unstable(); o.dedup(); o };
    fn sorted<T>(mut v: Vec<(u16, T)>) -> Vec<(u16, T)> { v.sort_by_key(|x| x.0); v.dedup_by_key(|x| x.0); v }
    let mut out = Lookup { kind: l.kind, flag: l.flag & 0x0E, ..Lookup::default() };
    for s in &l.subs {
        let s = match s {
            Sub::Single(v) => Sub::Single(sorted(v.iter().filter(|x| w.sign(x.0)).filter_map(|x| Some((map(&x.0)?, map(&x.1)?))).collect())),
            Sub::Multiple(v) => Sub::Multiple(sorted(v.iter().filter(|x| w.sign(x.0)).filter_map(|x| Some((map(&x.0)?, row(&x.1)?))).collect())),
            Sub::Alternate(v) => Sub::Alternate(sorted(v.iter().filter(|x| w.sign(x.0)).filter_map(|x| Some((map(&x.0)?, vec![map(x.1.first()?)?]))).collect())),
            Sub::Ligature(v) => Sub::Ligature(sorted(v.iter().filter(|x| w.sign(x.0)).filter_map(|x| {
                let set: Vec<_> = x.1.iter().filter(|y| y.0.iter().all(|g| w.sign(*g))).filter_map(|y| Some((row(&y.0)?, map(&y.1)?))).collect();
                if set.is_empty() { None } else { Some((map(&x.0)?, set)) }
            }).collect())),
            Sub::Rules(v) => Sub::Rules(sorted(v.iter().filter_map(|x| {
                let set: Vec<Rule> = x.1.iter().filter_map(|r| Some(Rule { back: row(&r.back)?, input: row(&r.input)?, ahead: row(&r.ahead)?, acts: r.acts.clone() })).collect();
                if set.is_empty() { None } else { Some((map(&x.0)?, set)) }
            }).collect())),
            Sub::Classed { cover, back, input, ahead, sets } => {
                let c = |c: &Classes| Classes(sorted(c.0.iter().filter_map(|x| Some((map(&x.0)?, x.1))).collect()));
                Sub::Classed { cover: set(cover), back: c(back), input: c(input), ahead: c(ahead), sets: sets.clone() }
            }
            Sub::Covers { back, input, ahead, acts } => Sub::Covers { back: back.iter().map(set).collect(), input: input.iter().map(set).collect(), ahead: ahead.iter().map(set).collect(), acts: acts.clone() },
            Sub::Reverse { back, ahead, map: m } => Sub::Reverse { back: back.iter().map(set).collect(), ahead: ahead.iter().map(set).collect(), map: sorted(m.iter().filter(|x| w.sign(x.0)).filter_map(|x| Some((map(&x.0)?, map(&x.1)?))).collect()) },
            _ => continue,
        };
        let ok = match &s {
            Sub::Single(v) => !v.is_empty(),
            Sub::Multiple(v) | Sub::Alternate(v) => !v.is_empty(),
            Sub::Ligature(v) => !v.is_empty(),
            Sub::Rules(v) => !v.is_empty(),
            Sub::Classed { cover, sets, .. } => !cover.is_empty() && sets.iter().any(|s| !s.is_empty()),
            Sub::Covers { back, input, ahead, .. } => back.iter().chain(input).chain(ahead).all(|c| !c.is_empty()),
            Sub::Reverse { back, ahead, map } => !map.is_empty() && back.iter().chain(ahead).all(|c| !c.is_empty()),
            _ => false,
        };
        if ok {
            out.subs.push(s);
        }
    }
    // Contexts are always written in one way.
    if out.kind == 5 {
        out.kind = 6;
    }
    out
}

/// Switches some joined signs off again. For each word: the other rows of the list that change with it, because they use the same rule.
pub fn switch_off(t: &mut Taken, kinds: &crate::layout::Kinds, words: &[alloc::string::String], glyph: &dyn Fn(u32) -> Option<u16>) -> Vec<(alloc::string::String, bool, Vec<&'static str>)> {
    use crate::shape::{swap_log, Item};
    let run = |t: &Taken, w: &str| -> Option<(Vec<u16>, Vec<crate::shape::Fired>, bool)> {
        let first: Vec<Item> = w.chars().enumerate().map(|(i, c)| Some(Item { g: glyph(c as u32)?, from: i as u16, ..Item::default() })).collect::<Option<_>>()?;
        let mut b = first.clone();
        let mut on: Vec<u16> = t.features.iter().flat_map(|f| f.1.iter().copied()).collect();
        on.sort_unstable();
        on.dedup();
        let r = Rules { swap: crate::layout::Layout { lookups: t.lookups.clone(), ..Default::default() }, place: Default::default(), kinds: kinds.clone() };
        let log = swap_log(&r, &on, &mut b);
        let same = b.len() == first.len() && b.iter().zip(&first).all(|x| x.0.g == x.1.g);
        Some((b.iter().map(|x| x.g).collect(), log, same))
    };
    let rows = rows();
    let mut out = Vec::new();
    for w in words {
        let before: Vec<_> = rows.iter().map(|r| run(t, r).map(|x| x.0)).collect();
        // A longer rule can hide a shorter one, so look again until nothing happens any more.
        for _ in 0..6 {
            let Some((_, mut log, same)) = run(t, w) else { break };
            if same { break; }
            log.sort_unstable();
            log.dedup();
            for (l, s, row, n) in log.into_iter().rev() {
                let subs = &mut t.lookups[l as usize].subs;
                let gone = match &mut subs[s as usize] {
                    Sub::Rules(v) => { v[row as usize].1.remove(n as usize); if v[row as usize].1.is_empty() { v.remove(row as usize); } v.is_empty() }
                    Sub::Classed { sets, .. } => { sets[row as usize].remove(n as usize); sets.iter().all(|s| s.is_empty()) }
                    Sub::Ligature(v) => { v[row as usize].1.remove(n as usize); if v[row as usize].1.is_empty() { v.remove(row as usize); } v.is_empty() }
                    _ => true,
                };
                if gone { subs.remove(s as usize); }
            }
        }
        let off = run(t, w).is_none_or(|x| x.2);
        let also = rows.iter().zip(before).filter(|(r, b)| **r != w.as_str() && run(t, r).map(|x| x.0) != *b).map(|x| *x.0).collect();
        out.push((w.clone(), off, also));
    }
    out
}

/// The rules for drawn rows: every sign becomes empty, the last one gets the drawing. A row inside a longer row of signs stays as it is.
/// `rows`: the glyphs of each row and its drawing.
/// `busy`: signs that stop a row when they stand beside it; `before`: only in front of it.
pub fn drawn(mut rows: Vec<(Vec<u16>, u16)>, empty: u16, busy: &[u16], before: &[u16]) -> Vec<Lookup> {
    rows.sort_by_key(|r| (core::cmp::Reverse(r.0.len()), r.0.clone()));
    let mut all: Vec<u16> = rows.iter().flat_map(|r| r.0.iter().copied()).collect();
    all.sort_unstable();
    all.dedup();
    let n = rows.len() as u16;
    // First the rules of the rows (that is what the feature starts), then the small swaps that they call.
    let mut out: Vec<Lookup> = Vec::new();
    for (i, (r, _)) in rows.iter().enumerate() {
        let one = |g: &u16| vec![*g];
        let near = |g: u16, more: &[u16]| { let mut v = [busy, more].concat(); v.push(g); v.sort_unstable(); v.dedup(); v };
        let last = r.len() as u16 - 1;
        let ahead: Vec<Vec<u16>> = r[1..].iter().map(one).collect();
        let mut more = ahead.clone();
        more.push(near(r[r.len() - 1], &[]));
        out.push(Lookup { kind: 6, subs: vec![
            Sub::Covers { back: vec![near(r[0], before)], input: vec![one(&r[0])], ahead, acts: vec![] },
            Sub::Covers { back: vec![], input: vec![one(&r[0])], ahead: more, acts: vec![] },
            Sub::Covers { back: vec![], input: r.iter().map(one).collect(), ahead: vec![], acts: (0..last).map(|k| (k, n)).chain([(last, n + 1 + i as u16)]).collect() },
        ], ..Lookup::default() });
    }
    out.push(Lookup { kind: 1, subs: vec![Sub::Single(all.iter().map(|g| (*g, empty)).collect())], ..Lookup::default() });
    for (r, g) in &rows {
        out.push(Lookup { kind: 1, subs: vec![Sub::Single(vec![(r[r.len() - 1], *g)])], ..Lookup::default() });
    }
    out
}

/// Rows of signs that coding fonts join. For the list on the page and for the test of the result.
pub const ROWS: &str = "-> --> ---> <- <-- <--- <-> <--> => ==> ===> <= <== <=== <=> <==> >= != !== == === =/= /= ~= =~ !~ ~- -~ ~~ ~> ~~> <~ <~~ <~> |> <| ||> <|| |||> <||| <|> || && &&& ?? ??? ?. ?: .. ... ..< .= .- := ::= :: ::: =: ;; ;;; ++ +++ ** *** // /// /* */ /** \\\\ \\\\\\ <!-- --- -- <$ $> <$> <* *> <*> <+ +> <+> <- -< >- >> >>> << <<< >>= <<= >>- -<< >-> <-< >=> <=< =>> =<< >>> |- -| |= |] [| {| |} [[ ]] {{ }} </ /> </> #{ #[ #( #_ #_( #? #! ## ### #### ^= %% ++= -= += *= __ @_ :> :< >: <: :? ?= !! <> ~@ /= /\\ \\/ |-> <-| |=> <=| ==== ----";
pub fn rows() -> Vec<&'static str> {
    let mut v: Vec<&str> = ROWS.split(' ').filter(|s| !s.is_empty()).collect();
    v.sort_unstable();
    v.dedup();
    v
}
