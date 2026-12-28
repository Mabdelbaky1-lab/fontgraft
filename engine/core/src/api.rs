//! The questions that the page, the worker and the command line ask: one text (JSON) goes in, one text and some files come out.
use crate::arabic::{plan, Plan, Wide};
use crate::font::{count, Font};
use crate::icons::Kind;
use crate::joined;
use crate::json::{list, q, Json};
use crate::kept;
use crate::licence::{self, copyrights, Answer, Licence};
use crate::mix::{arabic_size, frame, mix, Arabic, Extra, Frame, How, Job, Joined, Report};
use crate::outline::Move;
use crate::place::{Fit, Rule};
use crate::read::{fault, Fault, Tag};
use crate::shape::{plain, row, Rules};
use crate::write::Names;
use crate::zip::zip;
use alloc::{collections::{BTreeMap, BTreeSet}, format, string::{String, ToString}, sync::Arc, vec, vec::Vec};

struct Loaded {
    font: Font,
    file: String,
    /// The licence text that lay beside it.
    beside: Arc<String>,
    licence: Arc<Licence>,
    /// Which font of a collection it is, counted from 0.
    index: usize,
}
impl Loaded {
    /// The owners named in the text beside the font, but not those of a text that belongs to another font.
    fn owners(&self, x: &Taken) -> Vec<String> {
        let mut v = if x.licence.place == "other_text" { Vec::new() } else { copyrights(&x.beside) };
        if self.font.name(0).is_none() && !self.font.notice().is_empty() { v.insert(0, self.font.notice()); }
        v
    }
    /// Was it made with the patcher of Nerd Fonts? Then it holds icons of many owners, and does not name them.
    fn patched(&self) -> bool {
        self.beside.trim().is_empty() && (self.font.family().contains("Nerd Font") || self.font.name(5).is_some_and(|v| v.contains("Nerd Fonts")))
    }
    /// Words that the maker keeps, from the list.
    fn keep(&mut self, list: &[(String, Vec<String>)]) {
        // A text with a part for each icon set says itself which words are kept, and for which set.
        if !licence::sets(&self.beside).1.is_empty() { return; }
        let (family, l) = (self.font.family(), Arc::make_mut(&mut self.licence));
        for w in kept::words(list, &family) { if !l.reserved.contains(w) { l.reserved.push(w.clone()); } }
        l.reserved.sort();
        if l.answer == Answer::Allowed && !l.reserved.is_empty() { l.answer = Answer::NewName; }
    }
}
/// A font in one recipe: what it gives, and what counts for that of its licence text.
struct Taken {
    id: u32,
    what: Vec<&'static str>,
    beside: Arc<String>,
    licence: Arc<Licence>,
}
type Cut = (Arc<String>, Arc<Licence>);
#[derive(Default)]
pub struct Session {
    /// The bytes for the next "open".
    pub input: Vec<u8>,
    fonts: BTreeMap<u32, Loaded>,
    last: u32,
    /// Patterns for families, and the words that their makers keep.
    kept: Vec<(String, Vec<String>)>,
    plans: BTreeMap<String, Arc<Result<Plan, &'static str>>>,
    rules: BTreeMap<String, Arc<Option<Rules>>>,
    /// Licence texts with only the parts of some icon sets, and what they say.
    cuts: BTreeMap<String, Cut>,
    /// What the last question made: names and contents.
    pub files: Vec<(String, Vec<u8>)>,
}
const STYLES: [&str; 4] = ["regular", "bold", "italic", "bolditalic"];
const ROWS_ON: [Tag; 6] = [*b"ccmp", *b"locl", *b"rlig", *b"calt", *b"liga", *b"clig"];

/// One font of a recipe at one weight.
struct Pick {
    id: u32,
    font: Font,
    fake_bold: bool,
    fake_italic: bool,
}
impl Session {
    pub fn ask(&mut self, text: &str) -> String {
        self.files.clear();
        let Some(j) = Json::read(text) else { return wrong(&Fault { code: "bad_question", what: "JSON".into() }) };
        let a = match j.get("do").str().unwrap_or("") {
            "open" => self.open(&j),
            "close" => { let id = j.get("font").uint().unwrap_or(0) as u32; self.fonts.remove(&id); let k = format!("{id} "); self.plans.retain(|x, _| !x.starts_with(&k)); self.cuts.retain(|x, _| !x.starts_with(&k)); self.rules.retain(|x, _| !x.starts_with(&k)); Ok("{}".into()) }
            "kept" => {
                self.kept = j.get("list").list().iter().map(|x| (x.get("family").str().unwrap_or("").to_string(), x.get("words").list().iter().filter_map(|w| w.str().map(|w| w.to_string())).collect())).collect();
                let kept = &self.kept;
                self.fonts.values_mut().for_each(|f| f.keep(kept));
                Ok("{}".into())
            }
            "rights" => self.rights(j.get("recipe")).map(|r| r.text),
            "mix" => self.one(&j),
            "make" => self.make(&j),
            "shapes" => self.shapes(&j),
            _ => fault("bad_question", "do"),
        };
        a.unwrap_or_else(|f| wrong(&f))
    }
    fn open(&mut self, j: &Json) -> Result<String, Fault> {
        let data = Arc::new(core::mem::take(&mut self.input));
        let many = count(&data);
        let index = j.get("index").uint().unwrap_or(0);
        let font = Font::open(data, index)?;
        let beside = Arc::new(j.get("licence").str().unwrap_or("").to_string());
        let licence = Arc::new(licence::of(&font, &beside));
        let file = j.get("file").str().unwrap_or("").to_string();
        self.last += 1;
        let mut l = Loaded { font, file, beside, licence, index };
        l.keep(&self.kept);
        let text = self.about(self.last, &l.font, many, &l.licence, &l.file);
        self.fonts.insert(self.last, l);
        Ok(text)
    }
    fn about(&self, id: u32, f: &Font, many: usize, l: &Licence, file: &str) -> String {
        let has = |a: u32, z: u32| f.cmap.range(a..=z).count();
        let cell = f.cell();
        let rules = Rules::read(f);
        let mut rows = Vec::new();
        let mut choices = Vec::new();
        if let Some(r) = &rules {
            if cell.is_some() {
                for w in joined::rows() {
                    let t: Vec<u32> = w.chars().map(|c| c as u32).collect();
                    if let (Some(a), Some(b)) = (row(f, &t), plain(f, r, &t, &ROWS_ON)) {
                        if a.len() != b.len() || a.iter().zip(&b).any(|x| x.0.g != x.1.g) { rows.push(q(w)); }
                    }
                }
            }
            let mut seen: Vec<Tag> = Vec::new();
            for (t, _) in &r.swap.features {
                let c = t[0..2] == *b"ss" || t[0..2] == *b"cv" || t == b"zero";
                if !c || !(t == b"zero" || t[2].is_ascii_digit()) || seen.contains(t) { continue; }
                seen.push(*t);
                let mut signs: BTreeSet<char> = BTreeSet::new();
                for k in r.swap.feature(t) {
                    for s in &r.swap.lookups[k as usize].subs {
                        let from: Vec<u16> = match s { crate::layout::Sub::Single(v) => v.iter().map(|x| x.0).collect(), crate::layout::Sub::Alternate(v) => v.iter().map(|x| x.0).collect(), _ => continue };
                        signs.extend(f.cmap.range(0x21..0x250).filter(|c| from.binary_search(c.1).is_ok()).filter_map(|c| char::from_u32(*c.0)));
                    }
                }
                let signs: String = signs.into_iter().take(24).collect();
                choices.push(format!("{{\"tag\":{},\"name\":{},\"signs\":{}}}", q(&String::from_utf8_lossy(t)), q(&choice_name(f, t).unwrap_or_default()), q(&signs)));
            }
        }
        let var = f.var.as_ref().map_or("null".into(), |v| format!("{{\"axes\":{},\"named\":{}}}",
            list(v.axes.iter().map(|a| format!("{{\"tag\":{},\"min\":{},\"default\":{},\"max\":{}}}", q(&String::from_utf8_lossy(&a.tag)), a.min, a.def, a.max))),
            list(v.named.iter().map(|n| format!("{{\"name\":{},\"at\":{}}}", q(&f.name(n.0).unwrap_or_default()), list(n.1.iter().map(|x| x.to_string())))))));
        let letters = (0x620..0x64B).filter(|c| f.glyph(*c).is_some()).count();
        let forms = rules.as_ref().is_some_and(|r| !r.swap.of(&crate::arabic::SCRIPT, &[*b"init"]).is_empty());
        // Which private code points are there: the page has to know which icons of a prompt would be missing.
        let mut private: Vec<(u32, u32)> = Vec::new();
        for (c, _) in f.cmap.range(0xE000..=0xF8FF).chain(f.cmap.range(0xF0000..=0x10FFFF)) {
            match private.last_mut() { Some(l) if l.1 + 1 == *c => l.1 = *c, _ => private.push((*c, *c)) }
        }
        let private: String = private.iter().map(|r| if r.0 == r.1 { format!("{:X}", r.0) } else { format!("{:X}-{:X}", r.0, r.1) }).collect::<Vec<_>>().join(",");
        format!("{{\"font\":{id},\"private\":{},\"file\":{},\"fonts_in_file\":{many},\"family\":{},\"style\":{},\"version\":{},\"bytes\":{},\"units\":{},\"cell\":{},\"line\":{},\"weight\":{},\"bold\":{},\"italic\":{},\"outlines\":{},\"variable\":{var},\"glyphs\":{},\"characters\":{},\"rules_ok\":{},\"counts\":{{\"latin\":{},\"arabic\":{},\"cyrillic\":{},\"greek\":{},\"lines\":{},\"asian\":{},\"icons\":{}}},\"arabic\":{},\"joined\":{},\"choices\":{},\"licence\":{}}}",
            q(&private), q(file), q(&f.family()), q(&f.style()), q(&f.name(5).unwrap_or_default()), f.bytes, f.upem, cell.map_or("null".into(), |c| c.to_string()), { let (t, b) = crate::mix::line(f); crate::num::round((t - b) / f.upem * 100.0) / 100.0 }, f.weight(), f.bold(), f.italic(), q(if f.is_cff() { "otf" } else { "ttf" }), f.n, f.cmap.len(), rules.is_some(),
            has(0x21, 0x24F), has(0x600, 0x6FF), has(0x400, 0x4FF), has(0x370, 0x3FF), has(0x2500, 0x259F), has(0x2E80, 0x9FFF) + has(0xAC00, 0xD7AF), has(0xE000, 0xF8FF) + has(0xF0000, 0x10FFFF),
            q(if letters < 28 { "none" } else if !forms { "no_forms" } else if rules.as_ref().is_some_and(|r| !crate::arabic::level(r, f.upem)) { "not_level" } else { "yes" }), list(rows), list(choices), licence_text(l))
    }
    fn font(&self, id: u32) -> Result<&Loaded, Fault> {
        self.fonts.get(&id).ok_or(Fault { code: "no_such_font", what: id.to_string() })
    }
    /// The font for one style out of a list: regular, bold, italic, bold italic. What is missing comes from a variable font, or is made.
    fn pick(&self, j: &Json, bold: bool, italic: bool) -> Result<Pick, Fault> {
        let one = [j.clone()];
        let l = if let Json::List(v) = j { &v[..] } else { &one };
        let get = |i: usize| l.get(i).filter(|x| !x.is_null());
        // The order in which another style can help out: the right slant is worth more than the right weight.
        let order: [usize; 4] = match (bold, italic) { (false, false) => [0, 1, 2, 3], (true, false) => [1, 0, 3, 2], (false, true) => [2, 0, 3, 1], (true, true) => [3, 2, 1, 0] };
        let Some(i) = order.into_iter().find(|i| get(*i).is_some()) else { return fault("no_such_font", "") };
        let x = get(i).unwrap_or(&Json::Null);
        let id = x.uint().or(x.get("font").uint()).unwrap_or(0) as u32;
        let base = &self.font(id)?.font;
        let mut font = base.clone();
        if let Some(v) = &base.var {
            let at = x.get("at");
            let want = if bold { 700.0 } else { 400.0 };
            let user: Vec<f32> = v.axes.iter().map(|a| at.get(&String::from_utf8_lossy(&a.tag)).num().unwrap_or(if &a.tag == b"wght" { want } else { a.def })).collect();
            font = base.at(&user);
            // A light and a heavy end can be chosen for each style; a weight for the regular one does not count for the bold one.
            if bold && i & 1 == 0 {
                font = font.at_weight(want).unwrap_or(font);
            }
        }
        let is_bold = if font.var.as_ref().is_some_and(|v| v.axes.iter().any(|a| &a.tag == b"wght")) { font.weight() >= 600 || i & 1 != 0 } else { i & 1 != 0 };
        Ok(Pick { id, font, fake_bold: bold && !is_bold, fake_italic: italic && i < 2 })
    }
    fn plan(&mut self, p: &Pick) -> Arc<Result<Plan, &'static str>> {
        let k = format!("{} {:?} {}", p.id, p.font.var.as_ref().map(|v| &v.user), p.fake_bold);
        if let Some(x) = self.plans.get(&k) { return x.clone(); }
        let x = Arc::new(plan(&p.font, if p.fake_bold { p.font.upem * 0.035 } else { 0.0 }));
        self.plans.insert(k, x.clone());
        x
    }
    fn rules(&mut self, p: &Pick) -> Arc<Option<Rules>> {
        let k = format!("{} {:?}", p.id, p.font.var.as_ref().map(|v| &v.user));
        if let Some(x) = self.rules.get(&k) { return x.clone(); }
        let x = Arc::new(Rules::read(&p.font));
        self.rules.insert(k, x.clone());
        x
    }
    /// All fonts that a recipe uses, with what it takes from each.
    fn used(&self, r: &Json) -> Result<Vec<(u32, Vec<&'static str>)>, Fault> {
        let mut v: Vec<(u32, Vec<&'static str>)> = Vec::new();
        let mut put = |j: &Json, what: &'static str| -> Result<(), Fault> {
            let one = [j.clone()];
            let l = if let Json::List(v) = j { &v[..] } else { &one };
            for x in l.iter().filter(|x| !x.is_null()) {
                let id = x.uint().or(x.get("font").uint()).unwrap_or(0) as u32;
                self.font(id)?;
                match v.iter_mut().find(|e| e.0 == id) { Some(e) => if !e.1.contains(&what) { e.1.push(what) }, None => v.push((id, vec![what])) }
            }
            Ok(())
        };
        put(r.get("letters").get("font"), "letters")?;
        if v_is_font(r.get("joined").get("from")) { put(r.get("joined").get("from"), "joined")?; }
        if !r.get("arabic").is_null() { put(r.get("arabic").get("font"), "arabic")?; }
        for e in r.get("groups").list() {
            put(e.get("font"), if e.get("icons").str().is_some() { "icons" } else { "signs" })?;
        }
        if v.is_empty() { return fault("no_such_font", "letters"); }
        Ok(v)
    }
    /// The licence text of a font for this recipe. When it has a part for each icon set, only the parts stay whose signs the mix takes.
    fn cut(&mut self, r: &Json, id: u32, what: &[&str]) -> Cut {
        let l = &self.fonts[&id];
        let (head, sets) = licence::sets(&l.beside);
        if sets.is_empty() || what.iter().any(|w| !["icons", "signs"].contains(w)) { return (l.beside.clone(), l.licence.clone()); }
        let drawn = |c: u32| r.get("draw").list().iter().any(|d| match d.str() { Some("prompt") => (0xE0A0..=0xE0BF).contains(&c), Some("lines") => (0x2500..=0x257F).contains(&c), Some("blocks") => (0x2580..=0x259F).contains(&c), Some("braille") => (0x2800..=0x28FF).contains(&c), _ => false }) && crate::draw::knows(c);
        let asked: Vec<(u32, u32)> = r.get("groups").list().iter().filter(|g| { let one = [g.get("font").clone()]; let l = if let Json::List(v) = g.get("font") { &v[..] } else { &one }; l.iter().any(|x| x.uint().or(x.get("font").uint()) == Some(id as usize)) })
            .flat_map(|g| ranges(g.get("chars").str().unwrap_or(ALL_ICONS)).unwrap_or_default()).collect();
        let takes = |c: &Vec<(u32, u32)>| c.iter().any(|x| asked.iter().any(|a| { let (from, to) = (x.0.max(a.0), x.1.min(a.1)); from <= to && l.font.cmap.range(from..=to).any(|c| !drawn(*c.0)) }));
        let stay: Vec<bool> = sets.iter().map(|s| s.chars.as_ref().is_none_or(&takes)).collect();
        if stay.iter().all(|x| *x) { return (l.beside.clone(), l.licence.clone()); }
        let key = format!("{id} {}", stay.iter().map(|x| if *x { '1' } else { '0' }).collect::<String>());
        if let Some(x) = self.cuts.get(&key) { return x.clone(); }
        let text = sets.iter().zip(&stay).filter(|x| *x.1).fold(String::from(head), |t, x| t + x.0.text);
        let x = (Arc::new(text.clone()), Arc::new(licence::of(&l.font, &text)));
        self.cuts.insert(key, x.clone());
        x
    }
    fn rights(&mut self, r: &Json) -> Result<Rights, Fault> {
        let mut used: Vec<Taken> = self.used(r)?.into_iter().map(|(id, what)| { let (beside, licence) = self.cut(r, id, &what); Taken { id, what, beside, licence } }).collect();
        let all: Vec<&Loaded> = used.iter().map(|u| &self.fonts[&u.id]).collect();
        // The licence of Bitstream Vera and one that wants the whole result: nobody can prove here that the mix may be passed on.
        if used.iter().any(|u| ["OFL", "Ubuntu Font Licence", "GPL", "CC BY-SA"].contains(&u.licence.name)) {
            for u in used.iter_mut().filter(|u| u.licence.name == "Bitstream Vera" && u.licence.answer < Answer::NotClear) { Arc::make_mut(&mut u.licence).answer = Answer::NotClear; }
        }
        let lic: Vec<&Licence> = used.iter().map(|u| &*u.licence).collect();
        let mut answer = lic.iter().map(|l| l.answer).max().unwrap_or(Answer::NotClear);
        let clash = licence::conflict(&lic);
        if clash.is_some() && answer < Answer::NotClear { answer = Answer::NotClear; }
        let name = r.get("name").str().unwrap_or("").trim().to_string();
        let mut words: Vec<String> = lic.iter().flat_map(|l| l.reserved.iter().cloned()).chain(all.iter().map(|l| l.font.family())).chain(all.iter().filter_map(|l| l.font.name(1))).collect();
        words.sort();
        words.dedup();
        let bad = name_fault(&name, &words).or_else(|| name_fault_other(r.get("name_ar").str().unwrap_or(""), &words));
        // A free licence for the whole only when the rights of every part are clear.
        let result = if answer < Answer::NotClear { licence::result(&lic) } else { "" };
        let private = (answer >= Answer::NotClear).then(|| {
            let mut v: Vec<String> = Vec::new();
            for (l, _) in all.iter().zip(&lic).filter(|(_, l)| l.answer >= Answer::NotClear || clash.is_some_and(|c| l.name == c.0 || l.name == c.1)) { let f = l.font.family(); if !v.contains(&f) { v.push(f); } }
            v.join(", ")
        });
        let parts = list(used.iter().zip(&all).map(|(u, l)| format!("{{\"font\":{},\"family\":{},\"for\":{},\"full_text\":{},\"licence\":{}}}", u.id, q(&l.font.family()), list(u.what.iter().map(|w| q(w))), u.licence.name == "OFL" || !u.beside.trim().is_empty(), licence_text(&u.licence))));
        let text = format!("{{\"answer\":{},\"licence\":{},\"clash\":{},\"name_ok\":{},\"name_problem\":{},\"forbidden_names\":{},\"parts\":{parts}}}",
            q(answer.code()), q(result), clash.map_or("null".into(), |c| list([q(c.0), q(c.1)])), bad.is_none(),
            bad.as_ref().map_or("null".into(), |b| format!("{{\"code\":{},\"word\":{}}}", q(b.0), q(&b.1))), list(words.iter().filter(|w| !w.is_empty()).map(|w| q(w))));
        Ok(Rights { text, answer, bad: bad.map(|b| b.0), used, result, private })
    }
    fn names(&self, r: &Json, rights: &Rights, bold: bool, italic: bool) -> Names {
        let all: Vec<&Loaded> = rights.used.iter().map(|u| &self.fonts[&u.id]).collect();
        let lines = |id: u16| {
            let mut v: Vec<String> = Vec::new();
            for (l, u) in all.iter().zip(&rights.used) {
                for s in [l.font.name(id)].into_iter().flatten().chain(if id == 0 { l.owners(u) } else { vec![] }) {
                    if !v.iter().any(|x| x.contains(&s)) { v.push(s); }
                }
            }
            v
        };
        let made = rights.used.iter().zip(&all).map(|(u, l)| format!("{} ({})", l.font.family(), u.what.join(", "))).collect::<Vec<_>>().join("; ");
        let family = r.get("name").str().unwrap_or("").trim();
        Names {
            family: if name_fault(family, &[]).is_some() { "Untitled Mono".into() } else { family.into() },
            arabic: r.get("name_ar").str().unwrap_or("").trim().chars().take(31).collect(),
            bold, italic,
            copyright: lines(0).join("\n"),
            trademark: lines(7).join("\n"),
            licence: rights.own_use().unwrap_or_else(|| {
                let mut v = lines(13);
                // The whole is under the OFL as soon as one part is, also when no part says it in this place.
                if rights.result == "OFL" && !v.iter().any(|s| s.contains("Open Font Licen")) { v.insert(0, "This Font Software is licensed under the SIL Open Font License, Version 1.1. This license is available with a FAQ at: https://openfontlicense.org".into()); }
                v.join("\n\n")
            }),
            address: if rights.private.is_some() { String::new() } else {
                let v = lines(14);
                let ofl = |s: &&String| s.contains("openfontlicense.org") || s.contains("scripts.sil.org/OFL");
                if rights.result == "OFL" { v.iter().find(ofl).cloned().unwrap_or_else(|| "https://openfontlicense.org".into()) } else { v.into_iter().next().unwrap_or_default() }
            },
            about: format!("A changed version, made from parts of: {made}. Sizes and positions were changed."),
            version: "1.000".into(),
        }
    }
    fn style(&mut self, r: &Json, rights: &Rights, k: usize, only: Option<BTreeSet<u32>>, test: bool) -> Result<(Vec<u8>, Report, String), Fault> {
        let (bold, italic) = (k & 1 != 0, k & 2 != 0);
        let l = r.get("letters");
        let force = l.get("force").yes().then(|| l.get("cell").num().unwrap_or(0.6).clamp(0.3, 1.2));
        let first = self.pick(l.get("font"), false, false)?;
        let fr: Frame = frame(&first.font, force, r.get("line").num())?;
        let letters = self.pick(l.get("font"), bold, italic)?;
        let mut notes = Vec::new();
        let note = |v: &mut Vec<String>, code: &str, more: String| v.push(format!("{{\"code\":{}{more}}}", q(code)));

        // Joined signs
        let jo = r.get("joined");
        let drawn: Vec<String> = if jo.get("from").str() != Some("drawn") { Vec::new() } else if jo.get("rows").is_null() { crate::draw::DRAWN.iter().map(|s| s.to_string()).collect() } else { jo.get("rows").list().iter().filter_map(|x| x.str().map(|s| s.to_string())).collect() };
        let mut own_joined = !matches!(jo.get("from").str(), Some("none" | "drawn"));
        let without: Vec<String> = jo.get("without").list().iter().filter_map(|x| x.str().map(|s| s.to_string())).filter(|s| !s.is_empty() && s.len() < 12).collect();
        let mut graft = None;
        if v_is_font(jo.get("from")) {
            own_joined = false;
            graft = Some(self.pick(jo.get("from"), bold, italic)?);
        } else if own_joined && !without.is_empty() {
            // Its own signs, but not all: take them out and put the wanted ones in again.
            own_joined = false;
            graft = Some(self.pick(l.get("font"), bold, italic)?);
        }
        let graft_rules = graft.as_ref().map(|g| self.rules(g));
        if graft_rules.as_ref().is_some_and(|r| r.is_none()) { note(&mut notes, "joined_rules_damaged", String::new()); }

        // Arabic
        let ar = r.get("arabic");
        let mut arab = None;
        let mut arab_size = (1.0, BTreeSet::new());
        if !ar.get("font").is_null() {
            let p = self.pick(ar.get("font"), bold, false)?;
            let x = self.plan(&p);
            if let Err(code) = &*x { note(&mut notes, "arabic_not_possible", format!(",\"why\":{}", q(code))); }
            let wide = match ar.get("cells").str() { Some("auto") => Wide::Auto, Some("two") => Wide::Two, _ => Wide::One };
            let first = self.pick(ar.get("font"), false, false)?;
            let thick = self.pick(ar.get("font"), true, false)?;
            if let Ok(p) = &*self.plan(&first) { arab_size = arabic_size(p, self.plan(&thick).as_ref().as_ref().ok(), fr, ar.get("scale").num().unwrap_or(1.0).clamp(0.3, 3.0), wide); }
            arab = Some(x);
        }
        let mut extras: Vec<(Pick, Font, Vec<(u32, u32)>, How, bool)> = Vec::new();
        for g in r.get("groups").list() {
            let p = self.pick(g.get("font"), bold, italic)?;
            let chars = ranges(g.get("chars").str().unwrap_or(ALL_ICONS)).ok_or(Fault { code: "bad_question", what: "chars".into() })?;
            let icons = g.get("icons").str();
            let how = match icons { Some("mono") => How::Icons(Kind::Mono), Some(_) => How::Icons(Kind::Normal), None => How::Rule(rule(g)) };
            let wins = g.get("wins").yes() || (icons.is_some() && g.get("wins").is_null());
            let first = self.pick(g.get("font"), false, false)?.font;
            extras.push((p, first, chars, how, wins));
        }
        let mut draw = Vec::new();
        for d in r.get("draw").list() {
            match d.str() {
                Some("prompt") => draw.extend([(0xE0A0, 0xE0A2), (0xE0B0, 0xE0BF)]),
                Some("lines") => draw.push((0x2500, 0x257F)),
                Some("blocks") => draw.push((0x2580, 0x259F)),
                Some("braille") => draw.push((0x2800, 0x28FF)),
                _ => return fault("bad_question", "draw"),
            }
        }
        let strict = |v: u16| match v & 0xF { 2 => 3, 4..=7 => 2, 8.. => 1, _ => 0 };
        let embedding = rights.used.iter().map(|u| u.licence.embedding).max_by_key(|v| strict(*v)).unwrap_or(0);
        let job = Job {
            letters: &letters.font, first: (k > 0).then_some(&first.font), fake_bold: letters.fake_bold, fake_italic: letters.fake_italic, names: self.names(r, rights, bold, italic), force: force.is_some(), frame: fr, new_line: r.get("line").num().is_some(),
            freeze: l.get("choices").list().iter().filter_map(|t| t.str()?.as_bytes().try_into().ok()).collect(),
            zero: match l.get("zero").str() { Some("plain") => Some('p'), Some("dot") => Some('d'), Some("slash") => Some('s'), _ => None },
            own_joined, drawn,
            joined: match (&graft, graft_rules.as_deref()) {
                (Some(g), Some(Some(rules))) => Some(Joined { font: &g.font, rules, signs: jo.get("signs").yes(), more: jo.get("more").list().iter().filter_map(|t| t.str()?.as_bytes().try_into().ok()).collect(), without }),
                _ => None,
            },
            arabic: arab.as_deref().and_then(|p| p.as_ref().ok()).map(|plan| Arabic { plan, size: arab_size.0, two: arab_size.1.clone(), up: ar.get("up").num().unwrap_or(0.0).clamp(-0.5, 0.5) }),
            extras: extras.iter().map(|(p, first, chars, how, wins)| Extra { font: &p.font, first, fake_bold: p.fake_bold, fake_italic: p.fake_italic, chars: chars.clone(), how: match how { How::Icons(k) => How::Icons(*k), How::Rule(r) => How::Rule(*r) }, wins: *wins }).collect(),
            draw, only, embedding, test,
        };
        let (bytes, mut rep) = mix(&job)?;
        if graft.as_ref().is_some_and(|g| g.fake_bold) && job.joined.is_some() { note(&mut notes, "joined_not_bold", String::new()); }
        rep.notes.extend(notes);
        let text = format!("{{\"style\":{},\"file\":{},\"bytes\":{},\"glyphs\":{},\"characters\":{},\"cell\":{},\"units\":{},\"parts\":{},\"notes\":{},\"joined\":{}}}", q(STYLES[k]), q(&format!("{}.ttf", job.names.file())), bytes.len(), rep.glyphs, rep.chars, rep.cell, rep.upem, list(rep.parts.iter().cloned()), list(rep.notes.iter().cloned()), list(rep.rows.iter().map(|w| q(w))));
        Ok((bytes, rep, text))
    }
    /// One style for the view on the page. `only`: take from the icons and other scripts just what this text needs.
    fn one(&mut self, j: &Json) -> Result<String, Fault> {
        let r = j.get("recipe");
        let k = STYLES.iter().position(|s| Some(*s) == j.get("style").str()).unwrap_or(0);
        let rights = self.rights(r)?;
        if rights.answer == Answer::Forbidden { return Ok(format!("{{\"stopped\":\"forbidden\",\"rights\":{}}}", rights.text)); }
        let only = j.get("only").str().map(|s| s.chars().map(|c| c as u32).collect());
        let (bytes, _, text) = self.style(r, &rights, k, only, j.get("test").yes())?;
        self.files.push((String::from("view.ttf"), bytes));
        Ok(format!("{{\"made\":{text},\"rights\":{}}}", rights.text))
    }
    /// All styles in one .zip, with the licences. Only here a new name and a clear licence are needed.
    fn make(&mut self, j: &Json) -> Result<String, Fault> {
        let r = j.get("recipe");
        let rights = self.rights(r)?;
        let stop = match rights.answer {
            Answer::Forbidden => Some("forbidden"),
            Answer::NotClear if !j.get("checked").yes() => Some("not_clear"),
            _ => rights.bad,
        };
        if let Some(s) = stop { return Ok(format!("{{\"stopped\":{},\"rights\":{}}}", q(s), rights.text)); }
        let want: Vec<usize> = if r.get("styles").list().is_empty() { vec![0, 1, 2, 3] } else { r.get("styles").list().iter().filter_map(|s| STYLES.iter().position(|x| Some(*x) == s.str())).collect() };
        if want.is_empty() { return fault("bad_question", "styles"); }
        let (mut files, mut texts, mut chars) = (Vec::new(), Vec::new(), BTreeSet::new());
        for k in want {
            let (bytes, rep, text) = self.style(r, &rights, k, None, true)?;
            let n = self.names(r, &rights, k & 1 != 0, k & 2 != 0);
            files.push((format!("{}.ttf", n.file()), bytes));
            texts.push(text);
            chars.insert(rep.chars);
        }
        let family = r.get("name").str().unwrap_or("").trim().to_string();
        files.extend(self.papers(&family, &rights));
        files.push(("RECIPE.json".into(), self.recipe(r, &rights).into_bytes()));
        let folder: String = files[0].0.split('-').next().unwrap_or("font").into();
        let inside = list(files.iter().map(|f| q(&f.0)));
        let z = zip(&files.iter().map(|f| (format!("{folder}/{}", f.0), f.1.clone())).collect::<Vec<_>>());
        self.files.push((format!("{folder}.zip"), z));
        self.files.extend(files);
        Ok(format!("{{\"zip\":{},\"made\":{},\"files\":{inside},\"same_characters\":{},\"rights\":{}}}", q(&format!("{folder}.zip")), list(texts), chars.len() == 1, rights.text))
    }
    /// Fonts of one family with the same licence text share one file.
    fn licence_path(&self, rights: &Rights, u: &Taken) -> String {
        let family = |u: &Taken| self.fonts[&u.id].font.family().chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>();
        let n = rights.used.iter().position(|x| x.beside == u.beside && family(x) == family(u)).unwrap_or(0);
        format!("licences/{}-{}.txt", n + 1, family(u))
    }
    /// The choices as a file that the command line program reads again: fonts by their file names, counted from 1.
    fn recipe(&self, r: &Json, rights: &Rights) -> String {
        fn walk(j: &Json, font: bool, to: &dyn Fn(f64) -> f64) -> Json {
            match j {
                Json::Num(n) if font => Json::Num(to(*n)),
                Json::List(v) => Json::List(v.iter().map(|x| walk(x, font, to)).collect()),
                Json::Map(m) => Json::Map(m.iter().filter(|x| x.0 != "fonts").map(|(k, v)| (k.clone(), walk(v, k == "font" || k == "from", to))).collect()),
                _ => j.clone(),
            }
        }
        let to = |n: f64| rights.used.iter().position(|u| u.id as f64 == n).map_or(n, |i| i as f64 + 1.0);
        // With the licence text that lay beside the font: it can hold a reserved name and lines of owners that the font itself does not have.
        let files = Json::List(rights.used.iter().map(|u| {
            let l = &self.fonts[&u.id];
            let file = Json::Str(l.file.clone());
            let mut m = alloc::vec![(String::from("file"), file.clone())];
            if l.index > 0 { m.push(("index".into(), Json::Num(l.index as f64))); }
            if !u.beside.trim().is_empty() { m.push(("licence".into(), Json::Str(self.licence_path(rights, u)))); }
            if m.len() == 1 { file } else { Json::Map(m) }
        }).collect());
        let mut m = alloc::vec![(String::from("fonts"), files)];
        if let Json::Map(x) = walk(r, false, &to) { m.extend(x); }
        Json::Map(m).write()
    }
    /// The list of what came from where, and the full licences.
    fn papers(&self, family: &str, rights: &Rights) -> Vec<(String, Vec<u8>)> {
        let word = |w: &str| match w { "letters" => ("letters", "الحروف"), "joined" => ("joined signs", "العلامات الموصولة"), "arabic" => ("Arabic", "العربية"), "icons" => ("icons", "الأيقونات"), _ => ("other signs", "علامات أخرى") };
        let mut t = format!("{family}\n{}\n\nWhat is inside, and where it came from. Sizes and positions of all parts were changed.\nما بداخل هذا الخط، ومصدر كل جزء. تغيّرت أحجام الأجزاء ومواضعها.\n", "=".repeat(family.chars().count()));
        let mut out = Vec::new();
        for (n, u) in rights.used.iter().enumerate() {
            let l = &self.fonts[&u.id];
            let (en, ar): (Vec<_>, Vec<_>) = u.what.iter().map(|w| word(w)).unzip();
            t.push_str(&format!("\n{}. {} {}\n   Used for / استُخدم في: {} / {}\n", n + 1, l.font.family(), l.font.style(), en.join(", "), ar.join("، ")));
            if !l.file.is_empty() { t.push_str(&format!("   File / الملف: {}{}\n", l.file, if l.index > 0 { format!(", {}", l.index + 1) } else { String::new() })); }
            t.push_str(&format!("   {}\n", l.font.name(5).unwrap_or_default()));
            t.push_str(&format!("   Licence / الرخصة: {}\n", if u.licence.name.is_empty() { "not known / غير معروفة" } else { u.licence.name }));
            let mut seen = Vec::new();
            for s in [0, 7, 13, 14].iter().filter_map(|i| l.font.name(*i)).chain(l.owners(u)) {
                if !seen.contains(&s) { t.push_str(&format!("   {}\n", s.replace('\n', "\n   "))); seen.push(s); }
            }
            if l.patched() { t.push_str("   With icons from many sets, each under its own licence / فيه أيقونات من مجموعات كثيرة، ولكل منها رخصتها: https://github.com/ryanoasis/nerd-fonts\n"); }
            let sets: Vec<&str> = licence::sets(&u.beside).1.iter().filter(|s| s.chars.is_some()).map(|s| s.name).collect();
            if !sets.is_empty() { t.push_str(&format!("   Sets / المجموعات: {}\n", sets.join(", "))); }
            if !u.beside.trim().is_empty() {
                let path = self.licence_path(rights, u);
                t.push_str(&format!("   {}: {path}\n", if u.licence.place == "other_text" { "A text that was added and does not name this font / نص أُضيف ولا يذكر هذا الخط" } else { "Full text / النص الكامل" }));
                if !out.iter().any(|x: &(String, Vec<u8>)| x.0 == path) { out.push((path, u.beside.as_bytes().to_vec())); }
            }
        }
        if let (Some(s), Some(f)) = (rights.own_use(), &rights.private) {
            if rights.used.iter().any(|u| u.licence.name == "OFL" && u.beside.trim().is_empty()) {
                out.push(("licences/OFL.txt".into(), licence::OFL.as_bytes().to_vec()));
            }
            t.push_str(&format!("\n{s} Do not pass the result on.\nلاستعمالك الخاص فقط. حقوق {f} غير واضحة، فلا تشارك الناتج.\n"));
        }
        if rights.result == "OFL" {
            t.push_str("\nThe result as a whole is under the SIL Open Font License 1.1 (file OFL.txt). It may be used, changed and passed on, but not sold by itself.\nالخط الناتج كله تحت رخصة SIL Open Font License 1.1 (الملف OFL.txt). يجوز استخدامه وتعديله وتوزيعه، ولا يجوز بيعه وحده.\n");
            let mut c: Vec<String> = Vec::new();
            for u in &rights.used {
                let l = &self.fonts[&u.id];
                for s in l.font.name(0).into_iter().chain(l.owners(u)) { if !c.iter().any(|x| x.contains(&s)) { c.push(s); } }
            }
            out.push(("OFL.txt".into(), format!("{}\n\n{}", c.join("\n"), licence::OFL).into_bytes()));
        }
        out.push(("WHAT-IS-INSIDE.txt".into(), t.into_bytes()));
        out
    }
    /// Outlines for a table of icons on the page.
    fn shapes(&self, j: &Json) -> Result<String, Fault> {
        let l = self.font(j.get("font").uint().unwrap_or(0) as u32)?;
        let r = ranges(j.get("chars").str().unwrap_or("")).ok_or(Fault { code: "bad_question", what: "chars".into() })?;
        let (from, most) = (j.get("from").uint().unwrap_or(0), j.get("most").uint().unwrap_or(500).min(5000));
        let all: Vec<(u32, u16)> = r.iter().flat_map(|x| l.font.cmap.range(x.0..=x.1)).map(|x| (*x.0, *x.1)).collect();
        // Always in 1000 units, so that the page needs one size
        let s = 1000.0 / l.font.upem;
        let v = list(all.iter().skip(from).take(most).filter_map(|(c, g)| { let (o, w) = l.font.full(*g as usize)?; Some(format!("{{\"c\":{c},\"w\":{},\"path\":{}}}", crate::num::round(w * s), q(&o.moved(Move::size(s)).svg()))) }));
        Ok(format!("{{\"count\":{},\"shapes\":{v}}}", all.len()))
    }
}
struct Rights {
    text: String,
    answer: Answer,
    bad: Option<&'static str>,
    used: Vec<Taken>,
    /// The licence of the whole, "" when there is none.
    result: &'static str,
    /// Set when the result is only for the person who makes it: the fonts whose rights are not clear.
    private: Option<String>,
}
impl Rights {
    /// The one sentence that stands in the font, in the list and on the page.
    fn own_use(&self) -> Option<String> {
        self.private.as_ref().map(|f| format!("For your own use only. The rights of {f} are not clear."))
    }
}
/// What an icon group takes when it does not say it.
const ALL_ICONS: &str = "E000-F8FF,F0000-10FFFD";
fn v_is_font(j: &Json) -> bool {
    matches!(j, Json::Num(_) | Json::List(_) | Json::Map(_))
}
fn wrong(f: &Fault) -> String {
    format!("{{\"error\":{{\"code\":{},\"what\":{}}}}}", q(f.code), q(&f.what))
}
fn licence_text(l: &Licence) -> String {
    format!("{{\"answer\":{},\"name\":{},\"proof\":{},\"place\":{},\"reserved\":{},\"embedding\":{{\"value\":{},\"word\":{}}}}}", q(l.answer.code()), q(l.name), q(&l.proof), q(l.place), list(l.reserved.iter().map(|w| q(w))), l.embedding, q(licence::embedding_word(l.embedding)))
}
fn choice_name(f: &Font, t: &Tag) -> Option<String> {
    let d = f.table(b"GSUB");
    let l = d.u16(6) as usize;
    let i = (0..d.u16(l) as usize).find(|i| d.tag(l + 2 + i * 6) == *t)?;
    let at = l + d.u16(l + 6 + i * 6) as usize;
    let p = d.u16(at) as usize;
    if p == 0 { return None; }
    f.name(d.u16(at + p + 2)).filter(|_| d.u16(at + p + 2) > 255)
}
fn bare(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
}
/// Why a name cannot be used: a code and the word that stands in the way.
fn name_fault(n: &str, words: &[String]) -> Option<(&'static str, String)> {
    if n.is_empty() { return Some(("name_missing", String::new())); }
    if n.chars().count() > 27 { return Some(("name_too_long", "27".into())); }
    if let Some(c) = n.chars().find(|c| !(c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))) { return Some(("name_letters", c.to_string())); }
    if !n.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) { return Some(("name_letters", n.chars().take(1).collect())); }
    if ["regular", "bold", "italic", "oblique"].iter().any(|w| n.to_ascii_lowercase().split([' ', '-', '_']).any(|x| x == *w)) { return Some(("name_is_style", String::new())); }
    name_fault_other(n, words)
}
fn name_fault_other(n: &str, words: &[String]) -> Option<(&'static str, String)> {
    let b = bare(n);
    if b.is_empty() { return None; }
    words.iter().find(|w| { let w = bare(w); w.chars().count() > 1 && b.contains(&w) }).map(|w| ("name_reserved", w.clone()))
}
/// "2190-21FF, E0A0" — hexadecimal, as Unicode writes them.
pub(crate) fn ranges(s: &str) -> Option<Vec<(u32, u32)>> {
    s.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).map(|x| {
        let (a, b) = x.split_once('-').unwrap_or((x, x));
        let h = |t: &str| u32::from_str_radix(t.trim().trim_start_matches("U+"), 16).ok();
        Some((h(a)?, h(b)?)).filter(|r| r.0 <= r.1)
    }).collect()
}
fn rule(j: &Json) -> Rule {
    let n = |k: &str, or: f32, a: f32, z: f32| j.get(k).num().unwrap_or(or).clamp(a, z);
    Rule {
        fit: match j.get("fit").str() { Some("shrink") => Fit::Shrink, Some("fill") => Fit::Fill, Some("letters") => Fit::Letters, Some("keep") => Fit::Keep, _ => Fit::Fit },
        cells: match j.get("cells").uint() { Some(2) => 2, Some(1) => 1, _ => if j.get("cells").str() == Some("auto") { 0 } else { 1 } },
        together: j.get("together").yes(),
        overlap: n("overlap", 0.0, -0.3, 0.3),
        margin: n("margin", 0.0, 0.0, 0.4),
        across: match j.get("across").str() { Some("left") => -1, Some("right") => 1, _ => 0 },
        upright: match j.get("upright").str() { Some("bottom") => -1, Some("top") => 1, Some("line") => 2, _ => 0 },
        scale: n("scale", 1.0, 0.2, 4.0),
        right: n("right", 0.0, -1.0, 1.0),
        up: n("up", 0.0, -1.0, 1.0),
    }
}
