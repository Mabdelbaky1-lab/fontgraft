//! Fonts as people really drop them: bought, patched, old, from another system, several in one file. Each one is made here out of a test font.
use fontgraft_core::{api::Session, font::Font, json::Json, read::{Data, Put}};
use std::{collections::BTreeMap, sync::Arc};
const L: &str = "test-letters-regular.ttf";
const OFL: &str = "This Font Software is licensed under the SIL Open Font License, Version 1.1.";
fn read(n: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../families/fonts/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|_| panic!("the font {n} is not here"))
}
fn tables(b: &[u8]) -> BTreeMap<[u8; 4], Vec<u8>> {
    let d = Data(b);
    (0..d.u16(4) as usize).map(|i| 12 + i * 16).map(|r| (d.tag(r), d.part(d.u32(r + 8) as usize, d.u32(r + 12) as usize).0.to_vec())).collect()
}
fn pack(t: &BTreeMap<[u8; 4], Vec<u8>>, shift: usize) -> Vec<u8> {
    let mut o = if t.contains_key(b"CFF ") { b"OTTO".to_vec() } else { vec![0, 1, 0, 0] };
    [t.len() as u16, 0, 0, 0].iter().for_each(|x| o.p16(*x));
    let (mut at, mut body) = (12 + t.len() * 16, Vec::new());
    for (k, v) in t {
        o.extend(k);
        [0, (at + shift) as u32, v.len() as u32].iter().for_each(|x| o.p32(*x));
        body.extend(v);
        body.resize(body.len().next_multiple_of(4), 0);
        at = 12 + t.len() * 16 + body.len();
    }
    o.extend(body);
    o
}
/// Another list of names: (system, language, number, text). System 3 is Windows, 1 the old Mac.
fn named(b: &[u8], names: &[(u16, u16, u16, &str)]) -> Vec<u8> {
    let (mut head, mut text) = (Vec::new(), Vec::new());
    [0, names.len() as u16, 6 + 12 * names.len() as u16].iter().for_each(|x| head.p16(*x));
    for (p, l, id, s) in names {
        let s: Vec<u8> = if *p == 1 { s.bytes().collect() } else { s.encode_utf16().flat_map(|c| c.to_be_bytes()).collect() };
        [*p, u16::from(*p == 3), *l, *id, s.len() as u16, text.len() as u16].iter().for_each(|x| head.p16(*x));
        text.extend(s);
    }
    head.extend(text);
    let mut t = tables(b);
    t.insert(*b"name", head);
    pack(&t, 0)
}
/// Several fonts in one file.
fn collection(all: &[Vec<u8>]) -> Vec<u8> {
    let mut o = b"ttcf".to_vec();
    [0x10000, all.len() as u32].iter().for_each(|x| o.p32(*x));
    let (mut at, mut body) = (12 + all.len() * 4, Vec::new());
    for f in all {
        o.p32(at as u32);
        let b = pack(&tables(f), at);
        at += b.len();
        body.extend(b);
    }
    o.extend(body);
    o
}
fn open(s: &mut Session, b: Vec<u8>, more: &str) -> Json {
    s.input = b;
    Json::read(&s.ask(&format!("{{\"do\":\"open\"{more}}}"))).unwrap()
}
fn answer(b: Vec<u8>) -> (String, String) {
    let j = open(&mut Session::default(), b, "");
    let l = j.get("licence").clone();
    (l.get("answer").str().unwrap_or("").into(), l.get("place").str().unwrap_or("").into())
}

#[test]
fn every_record_of_a_name_is_read() {
    let both = |x: &str| named(&read(L), &[(3, 0x409, 1, "Halberd"), (3, 0x409, 13, OFL), (1, 0, 13, x), (3, 0x407, 13, x)]);
    assert_eq!(answer(both(OFL)).0, "allowed");
    assert_eq!(answer(both("You may not modify this font.")).0, "not_clear");
    assert_eq!(answer(both("Free for personal use.")).0, "not_clear");
    // Only the old Mac's record: a font from before 2000.
    assert_eq!(answer(named(&read(L), &[(1, 0, 1, "Halberd"), (1, 0, 13, "You may not modify this font.")])).0, "forbidden");
}
#[test]
fn a_sample_is_no_free_font() {
    for (id, x) in [(1, "Halberd Mono Trial"), (4, "Halberd Mono Demo"), (16, "Halberd PERSONAL USE ONLY"), (5, "Version 1.0; trial version")] {
        assert_eq!(answer(named(&read(L), &[(3, 0x409, 1, "Halberd"), (3, 0x409, id, x), (3, 0x409, 13, OFL)])), ("not_clear".into(), "name".into()), "{x}");
    }
}
/// Old OTF fonts often keep the word of the owner only in the table of the outlines.
#[test]
fn the_notice_inside_an_otf_is_read() {
    let with = |notice: &str| {
        let mut t = tables(&named(&read("test-letters.otf"), &[(3, 0x409, 1, "Halberd"), (3, 0x409, 14, "https://openfontlicense.org")]));
        let c = t[b"CFF "].clone();
        let d = Data(&c);
        let index = |x: &[u8]| { let mut o = vec![0, 1, 4]; o.p32(1); o.p32(1 + x.len() as u32); o.extend(x); o };
        let names = 4 + 2 + 1 + 8 + d.u32(4 + 7) as usize - 1;
        let top = names + 2 + 1 + 8;
        let end = top + d.u32(names + 7) as usize - 1;
        // The two places in the list of orders move by what comes in: order 1, "Notice", names the first text of the font (391).
        let mut new = c[top..end].to_vec();
        let by = 4 + index(notice.as_bytes()).len() - 2;
        for i in [1, 12] { let v = u32::from_be_bytes(new[i..i + 4].try_into().unwrap()) + by as u32; new[i..i + 4].copy_from_slice(&v.to_be_bytes()); }
        new.extend([28, 1, 135, 1]);
        let mut o = c[..names].to_vec();
        o.extend(index(&new));
        o.extend(index(notice.as_bytes()));
        o.extend(&c[end + 2..]);
        t.insert(*b"CFF ", o);
        pack(&t, 0)
    };
    let f = Font::open(Arc::new(with("Copyright 1994 Oasis")), 0).unwrap();
    assert_eq!(f.outline(40), Font::open(Arc::new(read("test-letters.otf")), 0).unwrap().outline(40), "the test itself broke the font");
    assert_eq!(answer(with("Copyright 1994 Oasis")).0, "allowed");
    assert_eq!(answer(with("Copyright 1994 Oasis. You may not modify this software.")).0, "not_clear");
    // And the owner stays named, when nothing else names him.
    let mut s = Session::default();
    open(&mut s, with("Copyright 1994 Oasis"), "");
    s.ask("{\"do\":\"make\",\"recipe\":{\"name\":\"Palm\",\"letters\":{\"font\":1}}}");
    let f = s.files.iter().find(|f| f.0.ends_with("Palm-Regular.ttf")).unwrap();
    assert_eq!(Font::open(Arc::new(f.1.clone()), 0).unwrap().name(0).unwrap(), "Copyright 1994 Oasis");
}
/// What a person makes from the third font of a collection must come out again from its recipe.
#[test]
fn the_recipe_names_the_font_inside_a_collection() {
    let other = named(&read(L), &[(3, 0x409, 1, "Other"), (3, 0x409, 13, OFL)]);
    let all = collection(&[other, read("test-letters-bold.ttf"), read("test-joins.ttf")]);
    let mut s = Session::default();
    for i in [1, 2] { assert!(open(&mut s, all.clone(), &format!(",\"file\":\"All.ttc\",\"index\":{i}")).get("fonts_in_file").uint() == Some(3)); }
    s.ask("{\"do\":\"make\",\"recipe\":{\"name\":\"Palm\",\"letters\":{\"font\":1},\"joined\":{\"from\":2}}}");
    let of = |s: &Session, n: &str| s.files.iter().find(|f| f.0.ends_with(n)).unwrap().1.clone();
    let (font, text) = (of(&s, "Palm-Regular.ttf"), String::from_utf8(of(&s, "RECIPE.json")).unwrap());
    let r = Json::read(&text).unwrap();
    let mut again = Session::default();
    for f in r.get("fonts").list() { assert_eq!(f.get("file").str(), Some("All.ttc")); open(&mut again, all.clone(), &format!(",\"file\":\"All.ttc\",\"index\":{}", f.get("index").uint().unwrap_or(0))); }
    again.ask(&format!("{{\"do\":\"make\",\"recipe\":{text}}}"));
    assert!(of(&again, "Palm-Regular.ttf") == font && of(&again, "RECIPE.json") == text.as_bytes());
    assert!(String::from_utf8(of(&s, "WHAT-IS-INSIDE.txt")).unwrap().contains("All.ttc, 3"), "the list says which font of the file it was");
}
/// Fonts from old Macs know their characters only by the Mac's own numbers.
#[test]
fn an_old_mac_font_has_its_letters() {
    let f = Font::open(Arc::new(read(L)), 0).unwrap();
    let mut c = Vec::new();
    [0, 1, 1, 0].iter().for_each(|x| c.p16(*x));
    c.p32(12);
    [0, 262, 0].iter().for_each(|x| c.p16(*x));
    c.extend((0..256u32).map(|b| f.glyph(match b { 0x20..0x7F => b, 0x8E => 0xE9, 0xD0 => 0x2013, _ => 0 }).unwrap_or(0) as u8));
    let mut t = tables(&read(L));
    t.insert(*b"cmap", c);
    let old = Font::open(Arc::new(pack(&t, 0)), 0).unwrap();
    for c in ['a', '~', 'é', '–'] { assert_eq!(old.glyph(c as u32), f.glyph(c as u32), "{c}"); }
}
/// One unit more or less is a slip of rounding, not another width. It is repaired, and said.
#[test]
fn widths_with_a_slip_of_one_unit() {
    let f = Font::open(Arc::new(read(L)), 0).unwrap();
    let with = |by: u16| {
        let mut t = tables(&read(L));
        let h = t.get_mut(b"hmtx").unwrap();
        for c in "aW;".chars() { let g = f.glyph(c as u32).unwrap() as usize * 4; h[g..g + 2].copy_from_slice(&(600 + by).to_be_bytes()); }
        pack(&t, 0)
    };
    let mut s = Session::default();
    assert_eq!(open(&mut s, with(1), "").get("cell").uint(), Some(600));
    let a = s.ask("{\"do\":\"mix\",\"recipe\":{\"name\":\"Palm\",\"letters\":{\"font\":1}}}");
    let new = Font::open(Arc::new(s.files[0].1.clone()), 0).unwrap();
    for c in 0x21..0x7F { assert_eq!(new.adv(new.glyph(c).unwrap() as usize), 600.0); }
    assert!(a.contains("\"code\":\"odd_widths\",\"count\":3,\"signs\":\";Wa\""), "{a}");
    assert!(open(&mut s, with(40), "").get("cell").is_null(), "but this one is no coding font");
}
/// A space that is two cells wide in the file: one cell in every style.
#[test]
fn a_space_with_a_wrong_width() {
    let g = Font::open(Arc::new(read(L)), 0).unwrap().glyph(32).unwrap() as usize * 4;
    let mut t = tables(&read(L));
    t.get_mut(b"hmtx").unwrap()[g..g + 2].copy_from_slice(&1200u16.to_be_bytes());
    let mut s = Session::default();
    open(&mut s, pack(&t, 0), "");
    for style in ["regular", "bold", "italic"] {
        s.ask(&format!("{{\"do\":\"mix\",\"style\":\"{style}\",\"recipe\":{{\"name\":\"Palm\",\"letters\":{{\"font\":1}}}}}}"));
        let f = Font::open(Arc::new(s.files[0].1.clone()), 0).unwrap();
        assert_eq!(f.adv(f.glyph(32).unwrap() as usize), 600.0, "{style}");
    }
}
/// The words that a maker keeps and writes only on his own site: the list of the page, for page and command line.
#[test]
fn the_list_of_kept_names() {
    let list = Json::read(&std::fs::read_to_string(format!("{}/../../page/fonts/fonts.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
    let list = list.get("reserved").write();
    let mut s = Session::default();
    let plex = named(&read(L), &[(3, 0x409, 1, "IBM Plex Oasis"), (3, 0x409, 13, OFL)]);
    assert_eq!(open(&mut s, plex.clone(), "").get("licence").get("answer").str(), Some("allowed"));
    assert_eq!(s.ask(&format!("{{\"do\":\"kept\",\"list\":{list}}}")), "{}");
    // It counts for fonts that are open already, and for the next ones.
    let mut try_it = |font: u32| s.ask(&format!("{{\"do\":\"rights\",\"recipe\":{{\"name\":\"My Plex\",\"letters\":{{\"font\":{font}}}}}}}"));
    assert!(try_it(1).contains("\"code\":\"name_reserved\",\"word\":\"Plex\""));
    let j = open(&mut s, plex, "");
    assert_eq!((j.get("licence").get("answer").str(), j.get("licence").get("reserved").write()), (Some("allowed_with_new_name"), "[\"Plex\"]".to_string()));
    let j = open(&mut s, named(&read(L), &[(3, 0x409, 1, "Complex Mono"), (3, 0x409, 13, OFL)]), "");
    assert_eq!(j.get("licence").get("answer").str(), Some("allowed"));
}
#[test]
fn patterns_of_the_list() {
    use fontgraft_core::kept::{fits, known};
    for (p, yes, no) in [
        ("^(IBM )?Plex", &["IBM Plex Mono", "plex sans"][..], &["Complex", "IBM Selectric"][..]), ("^Fira (Mono|Sans)", &["Fira Mono", "Fira Sans Condensed"], &["Fira Code", "FiraMono"]),
        ("^Hack\\b", &["Hack", "Hack Nerd Font"], &["Hackney"]), ("Oasis", &["New Oasis"], &["Oas"]), ("^(A|(B|C)D)? ?E", &["E", "AE", "CD E"], &["B E"]),
    ] {
        assert!(known(p), "{p}");
        for x in yes { assert!(fits(p, x), "{p} {x}"); }
        for x in no { assert!(!fits(p, x), "{p} {x}"); }
    }
    for p in ["a.b", "a*", "[ab]", "a+", "(a", "a{2}", "\\d", "a$"] { assert!(!known(p), "{p}"); }
    // Every line of the list must be understood, or a name would slip through.
    let list = Json::read(&std::fs::read_to_string(format!("{}/../../page/fonts/fonts.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
    for x in list.get("reserved").list() { assert!(known(x.get("family").str().unwrap()), "{}", x.write()); }
    // Patched fonts carry other names, and the word of the maker stays kept.
    for (family, word) in [("BlexMono Nerd Font", "Plex"), ("SauceCodePro Nerd Font Mono", "Source"), ("CaskaydiaCove Nerd Font", "Cascadia Code"), ("MonaspiceNe Nerd Font", "Neon"), ("IntoneMono Nerd Font", "Intel")] {
        assert!(list.get("reserved").list().iter().any(|x| fits(x.get("family").str().unwrap(), family) && x.get("words").list().iter().any(|w| w.str() == Some(word))), "{family} keeps {word}");
    }
}
/// The icons in a patched font have owners of their own, and the patched font does not name them.
#[test]
fn a_patched_font_is_named_as_one() {
    let mut s = Session::default();
    open(&mut s, named(&read(L), &[(3, 0x409, 1, "Halberd Nerd Font"), (3, 0x409, 5, "Version 1.0; Nerd Fonts 3.2.1"), (3, 0x409, 13, OFL)]), "");
    s.ask("{\"do\":\"make\",\"recipe\":{\"name\":\"Palm\",\"letters\":{\"font\":1}}}");
    let t = String::from_utf8(s.files.iter().find(|f| f.0.ends_with("WHAT-IS-INSIDE.txt")).unwrap().1.clone()).unwrap();
    assert!(t.contains("https://github.com/ryanoasis/nerd-fonts"), "{t}");
}
/// Letters under the licence of Bitstream Vera and a part under the OFL: for the own use yes, but nobody can say here that it may be passed on.
#[test]
fn vera_and_ofl() {
    let mut s = Session::default();
    open(&mut s, named(&read(L), &[(3, 0x409, 1, "Halberd"), (3, 0x409, 13, "Bitstream Vera is a trademark of Bitstream, Inc. Permission is hereby granted, free of charge, to any person obtaining a copy of the fonts")]), "");
    open(&mut s, read("test-joins.ttf"), "");
    let alone = s.ask("{\"do\":\"rights\",\"recipe\":{\"name\":\"Palm\",\"letters\":{\"font\":1}}}");
    assert!(alone.starts_with("{\"answer\":\"allowed_with_new_name\",\"licence\":\"Bitstream Vera\""), "{alone}");
    let r = "{\"name\":\"Palm\",\"letters\":{\"font\":1},\"joined\":{\"from\":2}}";
    let both = Json::read(&s.ask(&format!("{{\"do\":\"rights\",\"recipe\":{r}}}"))).unwrap();
    assert_eq!((both.get("answer").str(), both.get("licence").str(), both.get("clash").is_null()), (Some("not_clear"), Some(""), true));
    assert_eq!(both.get("parts").list()[0].get("licence").get("answer").str(), Some("not_clear"), "the page asks because of this part");
    s.ask(&format!("{{\"do\":\"make\",\"checked\":true,\"recipe\":{r}}}"));
    let f = &s.files.iter().find(|f| f.0.ends_with("Palm-Regular.ttf")).unwrap().1;
    assert_eq!(Font::open(Arc::new(f.clone()), 0).unwrap().name(13).unwrap(), "For your own use only. The rights of Halberd are not clear.");
}
/// One licence text with a part for each icon set. Only what a mix takes goes along, and each part is read by itself.
#[test]
fn a_licence_text_with_parts() {
    let mit = "Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files, to deal in the Software without restriction.";
    let text = |stone: &str| format!("Icons from several sets.\n\n==== Proof Icons 3 ==== all ====\nLicence: MIT\n\nCopyright 2026 The Proof Icons Authors\n{mit}\n\n\
==== Leaf 1.0 ==== E200-E2A9 ====\nMade by: Leaf Works\nLicence: OFL-1.1, with Reserved Font Name \"Leaf\"\n\nCopyright 2020 Leaf Works, with Reserved Font Name \"Leaf\"\nLeaf is free, open source, and GPL friendly.\n\n\
==== Stone 2 ==== EA60-EC1E ====\nLicence: CC-BY-4.0\n\n{stone}\n\n\
==== Edge ==== E0A0,E0A2,E0B0-E0B3 ====\nLicence: MIT\n\nCopyright 2013 Edge People\n{mit}\n\n\
==== Never there ==== F500-F510 ====\nLicence: MIT\n\nCopyright 2013 Nobody\n{mit}\n{}", (0..30).map(|i| format!("Copyright 20{i:02} Owner {i}\n")).collect::<String>());
    let by = "Creative Commons Attribution 4.0 International Public License. You may produce, reproduce, and Share Adapted Material. You may not offer or impose any additional or different terms or conditions on the Licensed Material.";
    let start = |t: &str| { let mut s = Session::default(); open(&mut s, read(L), ""); let a = open(&mut s, named(&read("test-icons.ttf"), &[(3, 0x409, 0, "Copyright 2026 The Proof Icons Authors"), (3, 0x409, 1, "Proof Icons")]), &format!(",\"licence\":{}", fontgraft_core::json::q(t))); (s, a.get("licence").get("answer").str().unwrap().to_string()) };
    let make = |s: &mut Session, more: &str| -> (Json, BTreeMap<String, String>) {
        let a = s.ask(&format!("{{\"do\":\"make\",\"recipe\":{{\"name\":\"Palm\",\"letters\":{{\"font\":1}},\"groups\":[{{\"font\":2,\"icons\":\"mono\"{more}}}]}}}}"));
        (Json::read(&a).unwrap(), s.files.iter().filter(|f| f.0.ends_with(".txt") || f.0.ends_with(".json")).map(|f| (f.0.clone(), String::from_utf8(f.1.clone()).unwrap())).collect())
    };
    let (mut s, answer) = start(&text(by));
    assert_eq!(answer, "allowed_with_new_name");
    let words = |j: &Json| j.get("rights").get("parts").list()[1].get("licence").get("reserved").write();
    // Everything: the part of a set that the font does not have stays behind.
    let (j, f) = make(&mut s, "");
    let t = &f["licences/2-ProofIcons.txt"];
    for x in ["Icons from several", "Proof Icons 3", "Leaf 1.0", "Stone 2", "Edge"] { assert!(t.contains(x), "{x}"); }
    assert!(!t.contains("Never there") && !f["WHAT-IS-INSIDE.txt"].contains("Nobody") && f["OFL.txt"].contains("Leaf Works"));
    assert_eq!(words(&j), "[\"Leaf\"]");
    // The edges of the prompt are drawn by the tool: that set is not in the font.
    let (_, f) = make(&mut s, "}],\"draw\":[\"prompt\"],\"more\":[{\"x\":1");
    assert!(!f["licences/2-ProofIcons.txt"].contains("Edge"));
    // One set: nothing of the others, no reserved word, and the same again from its own recipe.
    let (j, f) = make(&mut s, ",\"chars\":\"EA60-EA70\"");
    let t = f["licences/2-ProofIcons.txt"].clone();
    assert!(t.contains("==== Stone 2 ==== EA60-EC1E ====") && !t.contains("Leaf") && !t.contains("Edge") && !f["OFL.txt"].contains("Leaf"));
    assert_eq!((words(&j).as_str(), j.get("rights").get("parts").list()[1].get("licence").get("name").str()), ("[]", Some("CC BY")));
    let (mut again, _) = start(&t);
    assert!(make(&mut again, ",\"chars\":\"EA60-EA70\"").1 == f);
    // One part with a "no" closes only the mixes that use it.
    let (mut s, answer) = start(&text("You may not modify these pictures."));
    assert_eq!(answer, "not_clear");
    assert_eq!(make(&mut s, "").0.get("stopped").str(), Some("not_clear"));
    assert!(make(&mut s, ",\"chars\":\"E200-E210\"").0.get("stopped").is_null());
    // A part without any known licence is not clear, and a text whose own part names somebody else belongs to another font.
    assert_eq!(start(&text(by).replace("Licence: CC-BY-4.0", "Licence: ask")).1, "allowed_with_new_name", "the whole text says it too");
    assert_eq!(start(&text("Pictures.").replace("Licence: CC-BY-4.0", "Licence: ask")).1, "not_clear");
    // Also when the font itself says something free.
    let a = open(&mut Session::default(), read("test-icons.ttf"), &format!(",\"licence\":{}", fontgraft_core::json::q(&text("You may not modify these pictures."))));
    assert_eq!(a.get("licence").get("answer").str(), Some("not_clear"));
    assert_eq!(start(&text(by).replace("The Proof Icons Authors", "Halberd Type")).1, "not_clear");
}
/// All owners of a long licence text stay named, and four styles with one licence text bring it once.
#[test]
fn every_owner_once() {
    let text = format!("{}\n\n{OFL}", (0..40).map(|i| format!("Copyright 20{i:02} Owner {i}, The Proof Letters Authors\n")).collect::<String>());
    let more = format!(",\"licence\":{}", fontgraft_core::json::q(&text));
    let mut s = Session::default();
    for f in [L, "test-letters-bold.ttf"] { open(&mut s, read(f), &more); }
    s.ask("{\"do\":\"make\",\"recipe\":{\"name\":\"Palm\",\"letters\":{\"font\":[1,2]}}}");
    let of = |n: &str| s.files.iter().find(|f| f.0.ends_with(n)).unwrap().1.clone();
    let list = String::from_utf8(of("WHAT-IS-INSIDE.txt")).unwrap();
    let name = Font::open(Arc::new(of("Palm-Bold.ttf")), 0).unwrap().name(0).unwrap();
    for i in 0..40 { assert!(name.contains(&format!("Owner {i},")) && list.contains(&format!("Owner {i},")), "owner {i}"); }
    assert_eq!(s.files.iter().filter(|f| f.0.starts_with("licences/")).count(), 1);
    assert_eq!(list.matches("licences/1-ProofLetters.txt").count(), 2);
    let r = Json::read(&String::from_utf8(of("RECIPE.json")).unwrap()).unwrap();
    assert!(r.get("fonts").list().iter().all(|f| f.get("licence").str() == Some("licences/1-ProofLetters.txt")));
}

/// Bold and italic are found by what the font says about itself, not only by a number that is often wrong.
#[test]
fn a_bold_with_a_wrong_number_is_still_bold() {
    let look = |weight: Option<u16>, mac: u16, style: &str| {
        let mut t = tables(&named(&read(L), &[(3, 0x409, 1, "Finch Mono"), (3, 0x409, 2, style), (3, 0x409, 13, OFL)]));
        t.get_mut(b"head").unwrap()[44..46].copy_from_slice(&mac.to_be_bytes());
        match weight {
            None => { t.remove(b"OS/2"); }
            Some(w) => { let o = t.get_mut(b"OS/2").unwrap(); o[4..6].copy_from_slice(&w.to_be_bytes()); o[62..64].copy_from_slice(&[0, 0]); }
        }
        let j = open(&mut Session::default(), pack(&t, 0), "");
        (j.get("weight").uint().unwrap(), *j.get("bold") == Json::Bool(true), *j.get("italic") == Json::Bool(true))
    };
    for (weight, mac, style, want) in [
        (None, 0, "Regular", (400, false, false)), (None, 1, "Bold", (700, true, false)), (None, 2, "Oblique", (400, false, true)), (None, 3, "Bold Oblique", (700, true, true)),
        (Some(558), 1, "Bold", (700, true, false)), (Some(400), 1, "Bold", (700, true, false)), (Some(400), 0, "Bold Italic", (700, true, true)), (Some(4), 0, "Regular", (400, false, false)), (Some(7), 0, "Bold", (700, true, false)),
        (Some(300), 0, "Light", (300, false, false)), (Some(500), 0, "Medium", (500, false, false)), (Some(600), 0, "SemiBold", (600, true, false)), (Some(800), 1, "ExtraBold", (800, true, false)),
    ] {
        assert_eq!(look(weight, mac, style), want, "{weight:?} {mac} {style}");
    }
}
/// The page says how high the line of the font itself is: 1.02 + 0.3 of the em in this one.
#[test]
fn the_line_of_the_font_itself() {
    let mut t = tables(&read(L));
    let em = Data(&t[b"head"]).u16(18) as f32;
    let (up, down) = ((em * 1.02) as i16, (em * -0.3) as i16);
    let h = t.get_mut(b"hhea").unwrap();
    h[4..6].copy_from_slice(&up.to_be_bytes()); h[6..8].copy_from_slice(&down.to_be_bytes()); h[8..10].copy_from_slice(&[0, 0]);
    t.remove(b"OS/2");
    assert_eq!(open(&mut Session::default(), pack(&t, 0), "").get("line").num().map(|x| (x * 100.0 + 0.5) as i32), Some(132));
}
/// A point of a list that begins with "(c)" is no owner.
#[test]
fn a_point_of_a_list_is_no_owner() {
    use fontgraft_core::licence::copyrights;
    let text = "(a) You must give any other recipients a copy\n(c) You must retain, in the Source form of any Derivative Works\n(c) the original notices\n(c) 2016 Rook Lane\n(c) Rook Lane\n(c) by the Heron people\nCopyright 2020 Finch";
    assert_eq!(copyrights(text), ["(c) 2016 Rook Lane", "(c) Rook Lane", "(c) by the Heron people", "Copyright 2020 Finch"]);
}
