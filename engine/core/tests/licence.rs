//! The licence reader: one wrong "allowed" is worse than ten "not clear".
use fontgraft_core::licence::{conflict, names_kept, read, reserved, Answer::*, OFL};
fn ask(licence: &str, copyright: &str, beside: &str, bits: u16) -> (fontgraft_core::licence::Answer, &'static str) {
    let l = read(&[("licence", licence.into()), ("copyright", copyright.into()), ("text", beside.into())], bits, "Palm Mono");
    if l.answer != NotClear { assert!(!l.proof.is_empty(), "no proof for {licence}"); }
    (l.answer, l.name)
}
#[test]
fn answers() {
    let (yours, others) = (format!("Copyright 2026 The Palm Mono Project Authors\n\n{OFL}"), format!("Copyright 2020 The Oasis Mono Project Authors\n\n{OFL}"));
    let ofl = "This Font Software is licensed under the SIL Open Font License, Version 1.1.";
    for (l, c, t, bits, want) in [
        (ofl, "Copyright 2026 Palm", "", 0, (Allowed, "OFL")),
        (ofl, "Copyright 2026 Palm, with Reserved Font Name \"Palm\"", "", 0, (NewName, "OFL")),
        ("", "", OFL, 0, (NotClear, "OFL")), // the text names nobody: it can lie beside any font
        ("", "Copyright 2026 Palm", &yours, 0, (Allowed, "OFL")),
        ("", "Copyright 2026 Dune", &others, 0, (NotClear, "OFL")),
        (ofl, "", "", 2, (NotClear, "OFL")),
        ("This font is not licensed under the SIL Open Font License.", "", "", 0, (NotClear, "OFL")),
        ("The license is based on the SIL Open Font License.", "", "", 0, (NotClear, "OFL")),
        ("", "Palm is based upon the Open Source font Bitstream Vera.", "", 0, (NotClear, "Bitstream Vera")),
        ("Licensed under the Apache License, Version 2.0", "", "", 0, (Allowed, "Apache 2.0")),
        ("MIT License", "", "", 0, (Allowed, "MIT")),
        ("Copyright (c) 2003 by Bitstream, Inc. Bitstream Vera is a trademark. Permission is hereby granted, free of charge", "", "", 0, (NewName, "Bitstream Vera")),
        ("https://creativecommons.org/licenses/by/4.0/", "", "", 0, (Allowed, "CC BY")),
        ("https://creativecommons.org/licenses/by-nd/4.0/", "", "", 0, (Forbidden, "CC BY-ND")),
        ("https://creativecommons.org/licenses/by-nc/4.0/", "", "", 0, (NotClear, "CC BY-NC")),
        ("GNU General Public License version 3 with font exception", "", "", 0, (NotClear, "GPL")),
        ("You may not modify, adapt or translate this font.", "", "", 0, (Forbidden, "")),
        ("The font software may not be modified without permission.", "", "", 0, (Forbidden, "")),
        ("See the agreement of the shop.", "", "", 0, (NotClear, "")),
        ("", "Copyright 2026 Palm. All rights reserved.", "", 0, (NotClear, "")),
        ("", "", "", 0, (NotClear, "")),
        ("", "", "", 2, (Forbidden, "")),
        ("", "", "", 8, (NotClear, "")),
    ] { assert_eq!(ask(l, c, t, bits), want, "{l} | {c}"); }
}
#[test]
fn names_kept_back() {
    assert_eq!(reserved("Copyright 2026 A (a@example.org), with Reserved Font Name 'Palm' and 'Palm Code'."), ["Palm", "Palm Code"]);
    assert_eq!(reserved("Copyright 2026 A, with Reserved Font Name \u{201C}Palm\u{201D}"), ["Palm"]);
    assert_eq!(reserved("Copyright 2026 A with Reserved Font Names Palm, Dune and Oasis. All good"), ["Dune", "Oasis", "Palm"]);
    assert_eq!(reserved("Copyright (c) <dates>, <Owner>, with Reserved Font Name <Name>."), [""; 0]);
    assert_eq!(reserved("Digitized data copyright 2026, Palm Office,\nwith Reserved Font Name < Palm >,"), ["Palm"]);
    assert_eq!(reserved("Copyright 2026 A with Reserved Font Name\n\"Palm\""), ["Palm"]);
    assert_eq!(reserved("with Reserved Font Name <Reserved Font Name>."), [""; 0]);
    assert_eq!(reserved(OFL), [""; 0], "the licence itself speaks about such names but reserves none");
}
#[test]
fn two_that_do_not_fit() {
    let l = |t: &str| read(&[("licence", t.into())], 0, "");
    let (a, b, c) = (l("SIL Open Font License"), l("Ubuntu Font Licence 1.0"), l("MIT License"));
    assert!(conflict(&[&a, &b]).is_some() && conflict(&[&a, &c]).is_none());
}

/// Fonts that forbid or reserve something. Each of them speaks of a free licence in some way, and none may come out as allowed.
#[test]
fn never_allowed_by_mistake() {
    let ofl = format!("Copyright 2020 The Oasis Mono Project Authors\n\n{OFL}");
    let cases: &[(&str, &[(&'static str, &str)], u16)] = &[
        ("submit", &[("licence", "All rights reserved. To use this font you must submit license requests to Halberd Type.")], 0),
        ("permit", &[("licence", "All rights reserved. We do not permit licence transfers.")], 0),
        ("limit", &[("licence", "Commercial font. Please respect the limit license: 5 computers.")], 0),
        ("address with cc0", &[("licence", "All rights reserved."), ("address", "https://halberd.example/eula/7cc0a91f")], 0),
        ("number with cc0", &[("licence", "Commercial font. Licence number 4CC0-11F2. All rights reserved.")], 0),
        ("not public", &[("licence", "This font software is not in the public domain. All rights reserved.")], 0),
        ("not public, copyright", &[("copyright", "Copyright 2024 Halberd Type. This typeface is not public domain; a licence is needed.")], 0),
        ("unlike", &[("licence", "Unlike fonts under the SIL Open Font License, this font must be bought. All rights reserved.")], 0),
        ("not available", &[("licence", "This font is not available under the Open Font License.")], 0),
        ("trial", &[("licence", "Trial version. The full version will be released under the SIL Open Font License in 2030.")], 0),
        ("one part", &[("licence", "Commercial font. The hinting program ttfautohint is under the MIT license. All other rights reserved.")], 0),
        ("replaces", &[("licence", "Commercial licence. See the EULA. It replaces the Apache License of version 1.")], 0),
        ("description", &[("licence", "All rights reserved."), ("description", "A companion to fonts with an Open Font License.")], 0),
        ("no, and a text beside", &[("licence", "You may not adapt, translate or reverse engineer this font."), ("text", &ofl)], 0),
        ("no changes, and a text beside", &[("licence", "All rights reserved. Desktop licence for one user. No changes allowed."), ("text", &ofl)], 0),
        ("like", &[("licence", "Free for personal use. No changes allowed. Released under a licence like the Open Font License.")], 0),
        ("restricted", &[("licence", "This Font Software is licensed under the SIL Open Font License, Version 1.1.")], 2),
        ("restricted, nothing said", &[], 2),
        ("may not modify", &[("licence", "You may not modify this font.")], 0),
        ("strictly", &[("licence", "Modifying the font is strictly forbidden.")], 0),
        ("another language", &[("licence", "Das Verändern der Schrift ist verboten.")], 0),
        ("nothing", &[], 0),
        // More of my own
        ("no, in the text of the owner", &[("copyright", "Copyright 2024 Oasis"), ("text", "Copyright 2024 Oasis. MIT License. You may not modify the font.")], 0),
        ("free, then no", &[("licence", "Licensed under the SIL Open Font License. No changes allowed.")], 0),
        ("free, then sold", &[("licence", "MIT License. Evaluation copy, see the EULA.")], 0),
        ("some letters only", &[("licence", "Some letters of this font are licensed under the SIL Open Font License.")], 0),
        ("two lines, one sentence", &[("licence", "This font is not\nlicensed under the MIT License.")], 0),
        ("reserved, unread", &[("licence", "This Font Software is licensed under the SIL Open Font License, Version 1.1."), ("copyright", "Copyright 2024 Oasis, with Reserved Font Name")], 0),
        ("another address", &[("address", "https://halberd.example/scripts.sil.org/OFL")], 0),
        ("text of another font", &[("copyright", "Copyright 2024 Halberd Type."), ("text", &ofl)], 0),
    ];
    let mut wrong = Vec::new();
    for (n, texts, bits) in cases {
        let mut t: Vec<(&'static str, String)> = texts.iter().map(|x| (x.0, x.1.to_string())).collect();
        if !t.iter().any(|x| x.0 == "copyright") { t.push(("copyright", "Copyright 2024 Halberd Type.".into())); }
        let l = read(&t, *bits, "Halberd Mono");
        if l.answer < NotClear { wrong.push((*n, l)); }
    }
    assert!(wrong.is_empty(), "wrongly allowed: {} of {}: {wrong:#?}", wrong.len(), cases.len());
}
/// How real free fonts write it. They must stay free, or people learn to tick the box without reading.
#[test]
fn free_ones_stay_free() {
    for (l, a, name) in [
        ("This Font Software is licensed under the SIL Open Font License, Version 1.1. This license is available with a FAQ at: https://openfontlicense.org", "", "OFL"),
        ("Licensed under the Open Font License, version 1.1 or later", "", "OFL"),
        ("This Font Software is licensed under the SIL Open Font License, Version 1.1. This Font Software is distributed on an \u{2018}AS IS\u{2019} BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the SIL Open Font License for the specific language, permissions and limitations governing your use of this Font Software.", "", "OFL"),
        ("", "http://scripts.sil.org/OFL", "OFL"),
        ("", "https://openfontlicense.org/", "OFL"),
        ("SIL Open Font License 1.1", "", "OFL"),
        ("Licensed under the Apache License, Version 2.0", "http://www.apache.org/licenses/LICENSE-2.0", "Apache 2.0"),
        ("This font is released under the CC0 1.0 licence.", "", "CC0"),
        ("This font is in the public domain.", "", "public domain"),
        ("Released under MIT", "", "MIT"),
        (OFL, "", "OFL"),
    ] {
        let r = read(&[("licence", l.into()), ("copyright", "Copyright 2024 Oasis. All rights reserved.".into()), ("address", a.into())], 0, "Oasis Mono");
        assert_eq!((r.answer, r.name), (Allowed, name), "{l} {a} -> {r:?}");
    }
}
#[test]
fn names_kept_back_in_every_form() {
    let kept = |t: &str| reserved(&format!("Copyright 2024 Halberd Type, {t}\n\n{OFL}"));
    for (t, want) in [
        ("with Reserved Font Name \"Halberd\"", &["Halberd"][..]), ("Reserved Font Name: Halberd", &["Halberd"]), ("with Reserved Font Names Halberd and Quill", &["Halberd", "Quill"]),
        ("with Reserved Font Names 'Halberd' or 'Quill'", &["Halberd", "Quill"]), ("2024 Oasis. Halberd is a Reserved Font Name", &["Halberd"]), ("with Reserved Font Names Halberd & Quill", &["Halberd", "Quill"]),
        ("with RFN \"Halberd\"", &["Halberd"]), ("with Reserved Font Name O'Quill Mono", &["O'Quill Mono"]), ("with  Reserved  Font  Name  \"Halberd\"", &["Halberd"]),
        ("with Reserved Font\nName \"Halberd\"", &["Halberd"]), ("with Reserved Font Name St. Halberd", &["St. Halberd"]), ("with Reserved Font Name Halberd 2.0", &["Halberd"]),
        ("Reserved Font Name Halberd", &["Halberd"]),
    ] { assert_eq!(kept(t), want, "{t}"); }
    let flat = OFL.replace('\n', " ");
    assert_eq!((names_kept(OFL), names_kept(&flat)), ((vec![], false), (vec![], false)), "the licence itself reserves nothing and is no riddle");
    assert!(names_kept("Copyright 2024 A, with Reserved Font Name").1);
}
