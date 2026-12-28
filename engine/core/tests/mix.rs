//! What the engine promises, each promise with one test that attacks it. The fonts are made by tools/testfonts.py.
use fontgraft_core::{api::Session, font::Font, json::Json, shape::{plain, row, swap, Rules}};
use std::sync::Arc;
/// A font of the project by its name: the test fonts and the fonts of the page. All of them are in Git, so the tests run everywhere.
fn read(n: &str) -> Vec<u8> {
    let top = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    ["engine/families/fonts", "page/fonts/jetbrains-mono", "page/fonts/fira-code", "page/fonts/kawkab-mono", "page/fonts/readex-pro", "page/fonts/alyamama"].iter().find_map(|d| std::fs::read(format!("{top}/{d}/{n}")).ok()).unwrap_or_else(|| panic!("the font {n} is not here"))
}
fn session(files: &[&str]) -> Session {
    let mut s = Session::default();
    for f in files { s.input = read(f); let a = s.ask("{\"do\":\"open\"}"); assert!(a.starts_with("{\"font\""), "{f}: {a}"); }
    s
}
fn mix(s: &mut Session, recipe: &str, style: &str) -> (Font, Json, Vec<u8>) {
    let a = s.ask(&format!("{{\"do\":\"mix\",\"test\":true,\"style\":\"{style}\",\"recipe\":{recipe}}}"));
    let j = Json::read(&a).expect("answer is JSON");
    assert_eq!(s.files.len(), 1, "{a}");
    let b = s.files[0].1.clone();
    (Font::open(Arc::new(b.clone()), 0).unwrap(), j, b)
}
fn row_of(f: &Font, t: &str) -> (Vec<u16>, bool) {
    let c: Vec<u32> = t.chars().map(|c| c as u32).collect();
    let r = Rules::read(f).unwrap();
    let a = plain(f, &r, &c, &[*b"calt", *b"liga"]).unwrap();
    let b = row(f, &c).unwrap();
    let same = a.len() == b.len() && a.iter().zip(&b).all(|x| x.0.g == x.1.g);
    (a.iter().map(|x| x.g).collect(), !same)
}
const L: &str = "test-letters-regular.ttf";

#[test]
fn letters_alone_stay_byte_for_byte() {
    let mut s = session(&[L]);
    let (f, _, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1}}", "regular");
    let old = Font::open(Arc::new(read(L)), 0).unwrap();
    for g in 0..old.n { assert!(f.raw(g).0 == old.raw(g).0 || old.raw(g).i16(0) < 0, "glyph {g}"); assert_eq!(f.outline(g), old.outline(g)); }
    for w in ["=>", "!=", "===", "!=="] { assert_eq!(row_of(&f, w), row_of(&old, w), "{w}"); }
}
#[test]
fn the_same_recipe_gives_the_same_bytes() {
    let r = "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"arabic\":{\"font\":2},\"draw\":[\"lines\",\"prompt\"]}";
    let one = mix(&mut session(&[L, "KawkabMono-Regular.ttf"]), r, "bold").2;
    assert!(one == mix(&mut session(&[L, "KawkabMono-Regular.ttf"]), r, "bold").2);
}
#[test]
fn joined_signs_come_over_and_letters_do_not() {
    let mut s = session(&[L, "test-joins.ttf"]);
    let (f, j, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"joined\":{\"from\":2}}", "regular");
    for w in ["!=", "==", "====", "=>", "=====>", "||>"] { assert!(row_of(&f, w).1, "{w} must join"); }
    // Rules of the letters' own font are gone, rules that change letters stayed behind, exceptions still hold.
    for w in ["->", "::", "&&", "www", "fi", "0xFF"] { assert!(!row_of(&f, w).1, "{w} must not join"); }
    assert_eq!(row_of(&f, "!==").0[0], f.glyph('!' as u32).unwrap());
    assert!(!j.get("made").get("notes").list().iter().any(|n| n.get("code").str() == Some("rows_differ")));
    assert_eq!(j.get("made").get("parts").list().iter().find(|p| p.get("part").str() == Some("joined")).unwrap().get("letters_left_out").uint(), Some(4));
}
#[test]
fn single_rows_can_be_switched_off() {
    for from in ["\"letters\"", "2"] {
        let mut s = session(&[L, "test-joins.ttf"]);
        let (f, _, _) = mix(&mut s, &format!("{{\"name\":\"Palm\",\"letters\":{{\"font\":1}},\"joined\":{{\"from\":{from},\"without\":[\"!=\"]}}}}"), "regular");
        assert!(!row_of(&f, "!=").1);
        for w in ["==", "===", "=>"] { assert!(row_of(&f, w).1, "{w} from {from}"); }
    }
    // Both rows come from the same rule: the page has to hear it.
    let mut s = session(&[L, "test-joins.ttf"]);
    let (_, j, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"joined\":{\"from\":2,\"without\":[\"==\"]}}", "regular");
    assert!(j.get("made").get("notes").list().iter().any(|n| n.get("code").str() == Some("joined_also_off")));
    let (f, _, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"joined\":{\"from\":\"none\"}}", "regular");
    for w in ["==", "=>", "!="] { assert!(!row_of(&f, w).1); }
}
#[test]
fn drawn_rows_join_only_alone() {
    let mut s = session(&["JetBrainsMono-Regular.ttf"]);
    let (f, j, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"joined\":{\"from\":\"drawn\",\"rows\":[\"=>\",\"==\",\"!=\",\"<=\",\"-->\"]}}", "regular");
    for w in ["=>", "==", "!=", "<=", "-->"] {
        let (g, is) = row_of(&f, w);
        assert!(is && g.len() == w.len(), "{w}");
        // The drawing stays inside its cells.
        let b = f.outline(*g.last().unwrap() as usize).unwrap().bounds().unwrap();
        assert!(b.x0 >= -600.0 * (w.len() as f32 - 1.0) && b.x1 <= 600.0, "{w} {b:?}");
    }
    for w in ["===", "<==", "->", ">=", "<=>", "==>", "a=b"] { assert!(!row_of(&f, w).1, "{w} was not chosen"); }
    let all: Vec<&str> = j.get("made").get("joined").list().iter().filter_map(|x| x.str()).collect();
    assert_eq!(all, ["!=", "-->", "<=", "==", "=>"]);
}
#[test]
fn choices_become_normal_and_parts_keep_their_shape() {
    let mut s = session(&[L]);
    let (f, _, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1,\"choices\":[\"ss01\",\"zero\"]}}", "regular");
    let old = Font::open(Arc::new(read(L)), 0).unwrap();
    let shape = |f: &Font, c: char| f.outline(f.glyph(c as u32).unwrap() as usize).unwrap();
    assert_ne!(shape(&f, 'a'), shape(&old, 'a'));
    assert_eq!(shape(&f, 'å'), shape(&old, 'å'), "a letter that is built with the changed one keeps its look");
    // The slashed zero is built with the plain zero: it must not contain itself.
    assert!(shape(&f, '0').ends.len() > shape(&old, '0').ends.len());
}
#[test]
fn zeros() {
    let mut s = session(&[L]);
    let lines = |s: &mut Session, z: &str| { let (f, _, _) = mix(s, &format!("{{\"name\":\"Palm\",\"letters\":{{\"font\":1,\"zero\":\"{z}\"}}}}"), "regular"); f.outline(f.glyph(48).unwrap() as usize).unwrap().ends.len() };
    assert_eq!((lines(&mut s, "plain"), lines(&mut s, "dot"), lines(&mut s, "slash")), (2, 3, 3));
}
/// In Fira Code the slash of the zero touches the ring and cuts the hole into two: the ring is closed again from its own outer line.
#[test]
fn a_zero_whose_slash_touches_the_ring() {
    for file in ["FiraCode-Regular.ttf", "FiraCode-Bold.ttf"] {
        let mut s = session(&[file]);
        let old = Font::open(Arc::new(read(file)), 0).unwrap();
        let shape = |f: &Font| f.outline(f.glyph(48).unwrap() as usize).unwrap();
        for (how, lines) in [("plain", 2), ("dot", 3), ("slash", 3)] {
            let (f, j, _) = mix(&mut s, &format!("{{\"name\":\"Palm\",\"letters\":{{\"font\":1,\"zero\":\"{how}\"}}}}"), "regular");
            assert!(!j.get("made").get("notes").write().contains("zero_not_possible"));
            let (o, before) = (shape(&f), shape(&old));
            assert_eq!((o.ends.len(), o.bounds()), (lines, before.bounds()), "{file} {how}");
            // The hole reaches exactly as far as the two pieces did, so the ring keeps its thickness.
            let edges = |o: &fontgraft_core::outline::Outline, skip: usize| { let mut l: Vec<_> = o.lines().map(|l| l.iter().fold([1e9f32, 1e9, -1e9, -1e9], |b, p| [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)])).collect(); l.sort_by(|a, b| ((b[2] - b[0]) * (b[3] - b[1])).total_cmp(&((a[2] - a[0]) * (a[3] - a[1])))); l[1..3 - skip].iter().fold([1e9f32, 1e9, -1e9, -1e9], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[2]), b[3].max(p[3])]) };
            for (a, b) in edges(&o, 1).iter().zip(edges(&before, 0)) { assert!((a - b).abs() <= 1.0, "{file} {how} {a} {b}"); }
        }
    }
}
#[test]
fn arabic_joins_from_edge_to_edge() {
    let mut s = session(&[L, "KawkabMono-Regular.ttf", "ReemKufi-VF.ttf", "readex-arabic.ttf", "alyamama-arabic.ttf", "aref-ruqaa-arabic.ttf"]);
    for (font, wide) in [(2, "one"), (2, "auto"), (3, "one"), (4, "two"), (5, "auto")] {
        let (f, _, _) = mix(&mut s, &format!("{{\"name\":\"Palm\",\"letters\":{{\"font\":1}},\"arabic\":{{\"font\":{font},\"cells\":\"{wide}\"}}}}"), "regular");
        let r = Rules::read(&f).unwrap();
        for c in "بتثجحخسشصضطظعغفقكلمنهي".chars() {
            let get = |t: &[u8; 4]| { let mut b = row(&f, &[c as u32]).unwrap(); swap(&r, &r.swap.of(&[*b"arab"], &[*t]), &mut b); b[0].g as usize };
            for (t, left, right) in [(b"init", true, false), (b"medi", true, true), (b"fina", false, true)] {
                let g = get(t);
                let (b, w) = (f.outline(g).unwrap().bounds().unwrap(), f.adv(g));
                assert!(w == 600.0 || w == 1200.0);
                assert!(!left || b.x0 <= 0.0, "{c} {t:?} font {font}: gap on the left {}", b.x0);
                assert!(!right || b.x1 >= w, "{c} {t:?} font {font}: gap on the right");
                assert!(b.x0 > -60.0 && b.x1 < w + 60.0, "{c} {t:?} font {font} hangs over: {b:?}");
            }
        }
        // Old codes for terminals: always one cell
        for c in (0xFE8D..=0xFEFC).chain([0xFE80]) { assert_eq!(f.adv(f.glyph(c).unwrap_or_else(|| panic!("U+{c:04X}")) as usize), 600.0); }
        // A mark takes no room, and lam-alef stays two cells wide.
        assert_eq!(f.adv(f.glyph(0x64E).unwrap() as usize), 0.0);
        let mut b = row(&f, &[0x644, 0x627]).unwrap();
        fontgraft_core::shape::swap_some(&r, &r.swap.of(&[*b"arab"], &[*b"init"]), &mut b, &|i| i.from == 0);
        fontgraft_core::shape::swap_some(&r, &r.swap.of(&[*b"arab"], &[*b"fina"]), &mut b, &|i| i.from == 1);
        swap(&r, &r.swap.of(&[*b"arab"], &[*b"rlig"]), &mut b);
        assert_eq!((b.len(), f.adv(b[0].g as usize)), (1, 1200.0));
    }
    // A style whose letters climb cannot stand in cells: a reason, not a bad font. The page hears it already when the font is opened.
    s.input = read("aref-ruqaa-arabic.ttf");
    assert!(s.ask("{\"do\":\"open\"}").contains("\"arabic\":\"not_level\""));
    let (_, j, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"arabic\":{\"font\":6}}", "regular");
    assert!(j.get("made").get("notes").list().iter().any(|n| n.get("code").str() == Some("arabic_not_possible")));
}
/// Letters with an Arabic of their own (Kawkab Mono, Cascadia, DejaVu): their old rules must not bring back the old forms. All forms come from the chosen font.
#[test]
fn the_chosen_arabic_wins_over_the_arabic_of_the_letters() {
    let mut s = session(&["KawkabMono-Regular.ttf", "alyamama-arabic.ttf"]);
    for (font, style) in [(2, "regular"), (1, "italic")] {
        let (f, _, _) = mix(&mut s, &format!("{{\"name\":\"Palm\",\"letters\":{{\"font\":1}},\"arabic\":{{\"font\":{font}}}}}"), style);
        let (r, arab) = (Rules::read(&f).unwrap(), [*b"arab"]);
        // The old codes always hold the finished forms of the chosen font: end, beginning, middle.
        for (c, code) in [(0x628, 0xFE8F), (0x633, 0xFEB1), (0x639, 0xFEC9), (0x647, 0xFEE9), (0x64A, 0xFEF1), (0x6A9, 0xFB8E)] {
            for (k, t) in [(1, b"fina"), (2, b"init"), (3, b"medi")] {
                let mut b = row(&f, &[c]).unwrap();
                swap(&r, &r.swap.of(&arab, &[*b"ccmp", *b"locl"]), &mut b);
                swap(&r, &r.swap.of(&arab, &[*t]), &mut b);
                swap(&r, &r.swap.of(&arab, &[*b"rlig"]), &mut b);
                assert_eq!((b.len(), f.outline(b[0].g as usize)), (1, f.outline(f.glyph(code + k).unwrap() as usize)), "U+{c:04X} {} in {style}", String::from_utf8_lossy(t));
            }
        }
    }
}
#[test]
fn arrows_do_not_work_inside_arabic() {
    let mut s = session(&[L, "KawkabMono-Regular.ttf"]);
    let (f, _, _) = mix(&mut s, "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"arabic\":{\"font\":2}}", "regular");
    let r = Rules::read(&f).unwrap();
    assert!(r.swap.of(&[*b"arab"], &[*b"calt"]).is_empty() && !r.swap.of(&[*b"latn"], &[*b"calt"]).is_empty());
}
/// Without an Arabic part another font of the system draws the Arabic words, but the signs beside them still come from this one.
#[test]
fn signs_after_an_arabic_word_never_turn_into_others() {
    let mut s = session(&[L, "test-joins.ttf"]);
    for joined in ["", ",\"joined\":{\"from\":\"drawn\",\"rows\":[\"=>\",\">=\"]}", ",\"joined\":{\"from\":2}"] {
        let (f, _, _) = mix(&mut s, &format!("{{\"name\":\"Palm\",\"letters\":{{\"font\":1}}{joined}}}"), "regular");
        let r = Rules::read(&f).unwrap();
        for t in [*b"arab", *b"hebr"] {
            assert!(r.swap.of(&[t, *b"DFLT"], &[*b"calt", *b"liga", *b"clig"]).is_empty(), "{joined} {}", String::from_utf8_lossy(&t));
        }
        assert!(row_of(&f, "=>").1, "{joined}");
    }
}
#[test]
fn nothing_comes_out_without_right_and_name() {
    let mut s = session(&[L, "test-joins.ttf"]);
    let mut make = |name: &str, checked: bool| { let a = s.ask(&format!("{{\"do\":\"make\",\"checked\":{checked},\"recipe\":{{\"name\":{},\"letters\":{{\"font\":1}},\"joined\":{{\"from\":2}}}}}}", fontgraft_core::json::q(name))); let j = Json::read(&a).unwrap(); (j.get("stopped").str().unwrap_or("").to_string(), s.files.len()) };
    for (name, why) in [("", "name_missing"), ("Joins Neo", "name_reserved"), ("j-o-i-n-s", "name_reserved"), ("Proof Letters", "name_reserved"), ("My PROOF letters 2", "name_reserved"), ("Palm/Mono", "name_letters"), ("نخلة", "name_letters"), ("Palm Bold", "name_is_style"), ("A name that is far too long for old programs", "name_too_long")] {
        assert_eq!(make(name, true), (why.to_string(), 0), "{name}");
    }
    assert_eq!(make("Palm Mono", false).1, 8); // the .zip, four styles, OFL.txt, the list and the recipe
}
#[test]
fn a_font_that_forbids_changes_is_not_changed() {
    // The same letters, but their licence says no.
    let mut d = read(L);
    let (old, new): (Vec<u8>, Vec<u8>) = ("licensed under the SIL Open Font License", "yours to look at. You may not modify it.").into_pair();
    assert_eq!(old.len(), new.len());
    let i = d.windows(old.len()).position(|w| w == old).unwrap();
    d[i..i + new.len()].copy_from_slice(&new);
    let u: Vec<u8> = "openfontlicense".encode_utf16().flat_map(|c| c.to_be_bytes()).collect();
    while let Some(i) = d.windows(u.len()).position(|w| w == u) { d[i + 1] = b'x'; }
    let mut s = Session::default();
    s.input = d;
    let a = Json::read(&s.ask("{\"do\":\"open\"}")).unwrap();
    assert_eq!(a.get("licence").get("answer").str(), Some("forbidden"));
    for q in ["mix", "make"] { let a = s.ask(&format!("{{\"do\":\"{q}\",\"checked\":true,\"recipe\":{{\"name\":\"Palm\",\"letters\":{{\"font\":1}}}}}}")); assert!(a.contains("\"stopped\":\"forbidden\"") && s.files.is_empty()); }
}
trait Pair { fn into_pair(self) -> (Vec<u8>, Vec<u8>); }
impl Pair for (&str, &str) { fn into_pair(self) -> (Vec<u8>, Vec<u8>) { let f = |s: &str| s.encode_utf16().flat_map(|c| c.to_be_bytes()).collect(); (f(self.0), f(self.1)) } }
#[test]
fn all_styles_have_the_same_widths() {
    let mut s = session(&[L, "test-narrow.ttf", "test-joins.ttf", "ReemKufi-VF.ttf", "test-icons.ttf"]);
    let r = "{\"name\":\"Palm\",\"line\":1.4,\"letters\":{\"font\":[1,null,2,3]},\"arabic\":{\"font\":4,\"cells\":\"auto\"},\"groups\":[{\"font\":5,\"icons\":\"normal\"}],\"draw\":[\"lines\"]}";
    let all: Vec<Font> = ["regular", "bold", "italic", "bolditalic"].iter().map(|k| mix(&mut s, r, k).0).collect();
    let cell = |f: &Font| f.adv(f.glyph(77).unwrap() as usize);
    for f in &all[1..] {
        for (c, g) in f.cmap.iter() { assert_eq!(f.adv(*g as usize) / cell(f), all[0].adv(all[0].glyph(*c).unwrap() as usize) / cell(&all[0]), "U+{c:04X}"); }
        let l = |f: &Font| [4, 6, 8].map(|o| (f.table(b"hhea").i16(o) as f32 / f.upem * 1000.0).round());
        assert_eq!(l(f), l(&all[0]));
    }
}
#[test]
fn bad_questions_get_an_answer() {
    let mut s = session(&[L]);
    for q in ["", "{", "[]", "{\"do\":\"mix\"}", "{\"do\":\"make\",\"recipe\":{\"letters\":{\"font\":99}}}", "{\"do\":\"mix\",\"recipe\":{\"letters\":{\"font\":[]}}}", "{\"do\":\"mix\",\"recipe\":{\"letters\":{\"font\":1},\"groups\":[{\"font\":1,\"chars\":\"zz\"}]}}", "{\"do\":\"open\"}", "{\"do\":\"mix\",\"recipe\":{\"letters\":{\"font\":1},\"draw\":[\"cats\"]}}"] {
        assert!(s.ask(q).starts_with("{\"error\""), "{q}");
        assert!(s.files.is_empty());
    }
    for (head, code) in [(&b"wOF2"[..], "web_font"), (b"wOFF", "web_font"), (b"<svg", "not_a_font"), (b"", "not_a_font")] { s.input = head.to_vec(); assert!(s.ask("{\"do\":\"open\"}").contains(code)); }
}
#[test]
fn a_line_never_starts_beside_the_curve() {
    use fontgraft_core::outline::{Outline, Pt};
    let p = |x: f32, y: f32, on: bool| Pt { x, y, on };
    let mut o = Outline { p: vec![p(5.0, 5.0, false), p(5.0, 5.0, true)], ends: vec![1] };
    o.p.extend([p(0.0, 50.0, false), p(0.0, 0.0, true), p(100.0, 0.0, true), p(100.0, 100.0, true)]);
    o.ends.push(5);
    let mut d = Vec::new();
    o.encode(&mut d, false);
    let back = Outline::decode(fontgraft_core::read::Data(&d)).unwrap();
    assert_eq!(back.lines().count(), 1);
    assert!(back.lines().all(|l| l[0].on && l.len() == 4));
}

/// U+0301 and all its relatives take no cell, in every style, also when a style comes from another font. Every other sign has the same number of cells in all styles.
#[test]
fn accents_take_no_cell_and_widths_are_the_same_in_all_styles() {
    for files in [&["JetBrainsMono-Regular.ttf", "JetBrainsMono-Italic.ttf"][..], &["FiraCode-Regular.ttf", "JetBrainsMono-Italic.ttf"], &[L, "JetBrainsMono-Italic.ttf"]] {
        let mut s = session(files);
        let r = "{\"name\":\"Tern\",\"letters\":{\"font\":[1,null,2]}}";
        let (a, b) = (mix(&mut s, r, "regular").0, mix(&mut s, r, "italic").0);
        let cells = |f: &Font, g: u16| (f.adv(g as usize) / f.adv(f.glyph(0x4D).unwrap() as usize)).round() as i32;
        let mut n = 0;
        for f in [&a, &b] { for (c, g) in f.cmap.range(0x300..=0x36F) { assert_eq!(cells(f, *g), 0, "U+{c:04X} in {files:?}"); n += 1; } }
        assert!(n > 0 || files[0] == L);
        for (c, g) in a.cmap.iter() { if let Some(h) = b.glyph(*c) { assert_eq!(cells(&a, *g), cells(&b, h), "U+{c:04X} in {files:?}"); } }
    }
}
/// A font with unclear rights never gets a free licence: name 13 and 14 of the font, the list, the files and the answer for the page all say the same.
#[test]
fn unclear_rights_give_no_free_licence() {
    for (clear, licence) in [(false, ""), (true, "Copyright 2026 The Proof Letters Authors\\n\\nLicensed under the SIL Open Font License, Version 1.1.")] {
        let mut s = Session::default();
        // Without its names 13 and 14 the font says nothing about a licence.
        let mut quiet = read(L);
        let n = u16::from_be_bytes([quiet[4], quiet[5]]) as usize;
        let at = (0..n).map(|i| 12 + i * 16).find(|r| &quiet[*r..*r + 4] == b"name").map(|r| u32::from_be_bytes(quiet[r + 8..r + 12].try_into().unwrap()) as usize).unwrap();
        for i in 0..u16::from_be_bytes([quiet[at + 2], quiet[at + 3]]) as usize { let r = at + 6 + i * 12 + 6; if [13, 14].contains(&quiet[r + 1]) && quiet[r] == 0 { quiet[r + 1] = 200; } }
        s.input = quiet;
        let a = s.ask(&format!("{{\"do\":\"open\",\"licence\":\"{licence}\"}}"));
        assert_eq!(a.contains("\"answer\":\"not_clear\""), !clear, "{a}");
        s.input = read("readex-arabic.ttf");
        s.ask("{\"do\":\"open\"}");
        let r = "{\"name\":\"Tern\",\"letters\":{\"font\":1},\"arabic\":{\"font\":2}}";
        assert_eq!(s.ask(&format!("{{\"do\":\"make\",\"recipe\":{r}}}")).contains("\"stopped\":\"not_clear\""), !clear);
        let j = Json::read(&s.ask(&format!("{{\"do\":\"make\",\"checked\":true,\"recipe\":{r}}}"))).unwrap();
        let file = |n: &str| s.files.iter().find(|f| f.0.ends_with(n)).map(|f| f.1.clone());
        let (font, list) = (Font::open(Arc::new(file("Tern-Regular.ttf").unwrap()), 0).unwrap(), String::from_utf8(file("WHAT-IS-INSIDE.txt").unwrap()).unwrap());
        let own = "For your own use only. The rights of Proof Letters are not clear.";
        assert_eq!(font.name(13).unwrap() == own, !clear);
        assert_eq!(font.name(14).is_none(), !clear);
        assert_eq!((list.contains(own), list.contains("passed on, but not sold")), (!clear, clear));
        assert_eq!(s.files.iter().any(|f| f.0 == "OFL.txt"), clear);
        assert_eq!(j.get("rights").get("licence").str(), Some(if clear { "OFL" } else { "" }));
        assert!(font.name(0).unwrap().contains("Readex Pro Project Authors"), "no owner is dropped");
        assert!(s.files.iter().any(|f| f.0.starts_with("licences/") || f.0 == "OFL.txt"));
    }
}
