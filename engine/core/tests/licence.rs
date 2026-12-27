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
    let dune = format!("Copyright 2020 Halberd Type, with Reserved Font Name 'Dune'.\n\n{OFL}");
    let yours = format!("Copyright 2020 The Halberd Mono Project Authors\n\n{OFL}");
    let more = format!("{ofl}\n6) The font is free for one project of one person. Ask us before you change it.");
    let mit = "Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction";
    let scripts = format!("Copyright 2024 Halberd Type.\n\nThe build scripts are licensed under the MIT License:\n\n{mit}");
    let code = format!("Copyright 2024 Halberd Type.\n\nThe font files belong to Halberd Type. All code in this folder is under the MIT License:\n\n{mit}");
    let clause = format!("Copyright 2020 The Halberd Mono Project Authors\n\n\"Commons Clause\" License Condition v1.0\n\nThe grant of rights under the License will not include, and the License does not grant to you, the right to Sell the Software.\n\nMIT License\n\n{mit}");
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
        // Fonts that people really drop: bought, patched, old
        ("another font of the same owner", &[("copyright", "Copyright 1994 Halberd Type. All rights reserved."), ("address", "https://halberd.example/type/legal"), ("text", &dune)], 0),
        ("the same owner, a text without a font", &[("copyright", "Copyright 2015 Halberd Type. All rights reserved."), ("text", "Copyright 2015 Halberd Type\n\nLicensed under the Apache License, Version 2.0")], 0),
        ("a town with the same name", &[("copyright", "Copyright 2021 US Letterworks"), ("text", "Copyright 1990 The Regents of the University of Halberd. All rights reserved.\n\nRedistribution and use in source and binary forms, with or without modification, are permitted provided that")], 0),
        ("made with a free tool", &[("licence", "This font was made with FontForge, which is licensed under the BSD License.")], 0),
        ("letters of another font", &[("licence", "This font contains glyphs from Oasis Mono, released under the MIT License.")], 0),
        ("the source only", &[("licence", "The source code of this font is licensed under the MIT License. The font files are proprietary.")], 0),
        ("the scripts beside it", &[("text", &scripts)], 0),
        ("the code beside it", &[("text", &code)], 0),
        ("must not be altered", &[("licence", "Licensed under the SIL Open Font License. The font must not be altered.")], 0),
        ("no part may be changed", &[("licence", "MIT License. No part of this font may be modified.")], 0),
        ("may not be passed on", &[("licence", "MIT License. This file may not be redistributed.")], 0),
        ("some letters under the GPL", &[("licence", "Licensed under the SIL Open Font License. Some letters come from Oasis, which is under the GPL.")], 0),
        ("to be bought", &[("licence", "Licensed under the SIL Open Font License. To use it in a product, purchase a licence.")], 0),
        ("for customers", &[("licence", "Licensed under the SIL Open Font License for registered customers.")], 0),
        ("an agreement", &[("licence", "MIT License. See also the licence agreement that came with your order.")], 0),
        ("not all of it", &[("licence", "MIT License. This does not apply to the bold style.")], 0),
        ("trial in the name", &[("licence", "Licensed under the SIL Open Font License."), ("name", "Halberd Mono Trial")], 0),
        ("demo in the name", &[("licence", "Licensed under the SIL Open Font License."), ("name", "Halberd Mono DEMO")], 0),
        ("personal use in the version", &[("licence", "Licensed under the SIL Open Font License."), ("name", "Version 1.0; PERSONAL USE ONLY")], 0),
        ("two records, one no", &[("licence", "Licensed under the SIL Open Font License."), ("licence", "You may not modify this font.")], 0),
        ("a secret", &[("licence", "SIL Open Font License"), ("trademark", "Unpublished work. Confidential.")], 0),
        ("one more line in the free text", &[("copyright", "Copyright 2020 The Oasis Mono Project Authors"), ("text", &more)], 0),
        ("a harmless sentence without its licence", &[("licence", "MIT License. You may not offer or impose any additional or different terms, and pay for each computer.")], 0),
        ("for some people only", &[("licence", "This font is available under the SIL Open Font License for non-profit use.")], 0),
        ("to some people only", &[("licence", "This font is licensed under the MIT License to the staff of Halberd Type.")], 0),
        ("free, but", &[("licence", "Licensed under the SIL Open Font License, but ask first.")], 0),
        ("free, and a price", &[("licence", "License: OFL. Use in products requires payment.")], 0),
        ("half of it sold", &[("licence", "Licensed under the SIL Open Font License. Bold and italic are commercial.")], 0),
        ("a clause on top", &[("copyright", "Copyright 2020 The Halberd Mono Project Authors"), ("text", &clause)], 0),
        ("own use, from this tool", &[("licence", "For your own use only. The rights of Oasis are not clear."), ("text", &yours)], 0),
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

/// How real free fonts speak whose text is longer than one sentence.
#[test]
fn free_ones_with_long_texts() {
    let file = |n: &str| std::fs::read_to_string(format!("{}/tests/licences/{n}.txt", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let vera = "Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is a trademark of Bitstream, Inc.\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of the fonts accompanying this license (\"Fonts\") and associated documentation files (the \"Font Software\"), to reproduce and distribute the Font Software, including without limitation the rights to use, copy, merge, publish, distribute, and/or sell copies of the Font Software.\n\nThe Font Software may be modified, altered, or added to, and in particular the designs of glyphs or characters in the Fonts may be modified and additional glyphs or characters may be added to the Fonts, only if the fonts are renamed to names not containing either the words \"Bitstream\" or the word \"Vera\".\n\nThe Font Software may be sold as part of a larger software package but no copy of one or more of the Font Software typefaces may be sold by itself.";
    let dejavu = format!("Fonts are (c) Bitstream (see below). Oasis changes are in public domain. Glyphs imported from Arbor fonts are (c) A. Person (see below)\n\nBitstream Vera Fonts Copyright\n------------------------------\n\n{vera}");
    let halfway = format!("The work in the Oasis project is Copyright 2018 The Oasis Authors and licensed under the MIT License\n\nThe work in the older project was committed to the public domain.\n\nBitstream Vera Sans Mono Copyright 2003 Bitstream Inc. and licensed under the Bitstream Vera License with Reserved Font Names \"Bitstream\" and \"Vera\"\n\n{vera}");
    let copied = format!("Copyright (c) 2009, A. Person (http://oasis.example, a@oasis.example),\nwith Reserved Font Name Oasis Mono.\n\nThis Font Software is licensed under the SIL Open Font License, Version 1.1.\nThis license is copied below, and is also available with a FAQ at:\nhttp://scripts.sil.org/OFL\n\n{OFL}");
    let icons = "Pictures Free License\n---------------------\n\nThis icon collection is released as free, open source, and GPL friendly. You may use it for commercial projects, open source projects, or anything really.\n\n# Fonts: Apache 2.0 (https://www.apache.org/licenses/LICENSE-2.0)\nAll web and desktop fonts are distributed under the Apache 2.0 license.\n";
    let by = "Attribution 4.0 International\n\nCreative Commons Attribution 4.0 International Public License\n\nBy exercising the Licensed Rights (defined below), You accept and agree to be bound by the terms and conditions of this Creative Commons Attribution 4.0 International Public License (\"Public License\").\n\n     a. reproduce and Share the Licensed Material, in whole or in part; and\n     b. produce, reproduce, and Share Adapted Material.\n\n     No downstream restrictions. You may not offer or impose any additional or different terms or conditions on, or apply any Effective Technological Measures to, the Licensed Material if doing so restricts exercise of the Licensed Rights by any recipient of the Licensed Material.\n\nThe text of the Creative Commons public licenses is dedicated to the public domain under the CC0 Public Domain Dedication.";
    let old = "Created by A. Person using his own tools and FontForge. Copyright 2006 A. Person. Released under the SIL Open Font License, http://scripts.sil.org/OFL.";
    for (n, place, l, answer, name) in [
        ("Apache, whole", "text", format!("Copyright 2015 The Oasis Mono Project Authors\n{}", file("Apache-2.0")), Allowed, "Apache 2.0"),
        ("Apache, whole and inside", "licence", file("Apache-2.0"), Allowed, "Apache 2.0"),
        ("BSD, whole", "text", format!("Copyright 2015 The Oasis Mono Project Authors\n{}", file("BSD-2-Clause")), Allowed, "BSD"),
        ("CC BY, whole", "text", format!("Copyright 2015 The Oasis Mono Project Authors\n{by}"), Allowed, "CC BY"),
        ("CC BY, the real text", "text", format!("Copyright 2015 The Oasis Mono Project Authors\n{}", file("CC-BY-SA-4.0").lines().filter(|l| !l.contains("BY-SA") && !l.contains("ShareAlike.")).collect::<Vec<_>>().join("\n").replace("-ShareAlike", "").replace("ShareAlike", "").replace(" and Creative", "\nCreative")), Allowed, "CC BY"),
        ("CC BY-SA, whole", "text", format!("Copyright 2015 The Oasis Mono Project Authors\n{}", file("CC-BY-SA-4.0")), NotClear, "CC BY-SA"),
        ("GPL, whole", "text", format!("Copyright 2015 The Oasis Mono Project Authors\n{}", file("GPL-3.0-or-later")), NotClear, "GPL"),
        ("Unlicense", "licence", "This is free and unencumbered software released into the public domain.\n\nAnyone is free to copy, modify, publish, use, compile, sell, or\ndistribute this software, either in source code form or as a compiled\nbinary, for any purpose, commercial or non-commercial, and by any\nmeans.\n\nWe make this dedication for the benefit of the public at large and to the detriment of our heirs and successors.\n\nFor more information, please refer to <https://unlicense.org>".into(), Allowed, "Unlicense"),
        ("old and with a tool", "copyright", old.into(), Allowed, "OFL"),
        ("the text copied inside", "licence", copied, NewName, "OFL"),
        ("friendly to the GPL", "text", format!("Copyright 2015 The Oasis Mono Project Authors\n\n{icons}"), Allowed, "Apache 2.0"),
        ("Vera", "licence", vera.into(), NewName, "Bitstream Vera"),
        ("grown out of Vera", "licence", dejavu, NewName, "Bitstream Vera"),
        ("half Vera, half MIT", "licence", halfway, NewName, "Bitstream Vera"),
        ("a name with Code", "licence", "Oasis Code is licensed under the SIL Open Font License, Version 1.1.".into(), Allowed, "OFL"),
    ] {
        let r = read(&[(place, l), ("copyright", "Copyright 2015 The Oasis Mono Project Authors".into())], 0, "Oasis Mono");
        assert_eq!((r.answer, r.name), (answer, name), "{n}: {r:?}");
        if name == "Bitstream Vera" { assert!(["Bitstream", "Vera"].iter().all(|w| r.reserved.iter().any(|x| x == w)), "{n}: the licence itself keeps these two words: {:?}", r.reserved); }
    }
}
/// A text beside the font counts when its owner speaks about this font. Lines as real files have them.
#[test]
fn whose_text_is_it() {
    for (line, family, copyright, want) in [
        ("Copyright 2020 The Oasis Mono Project Authors (https://oasis.example)", "Oasis Mono", "Copyright 2020 Somebody", true),
        ("Copyright 2015-2022 The Oasis Kufi Project Authors, with Reserved Font Name \"Dune Sans\".", "Oasis Kufi", "", true),
        ("Copyright \u{a9} 2017 Oasis Corp. with Reserved Font Name \"Reed\"", "Oasis Reed Mono", "Copyright \u{a9} 2017 Oasis Corp. All rights reserved.", true),
        ("Copyright (c) 2019 Oasis Corporation, with Reserved Font Name Dune Code", "Dune Mono", "", true),
        ("Copyright (c) 2015, A. Person (a@oasis.example). Copyright 2010 Dune Systems, with Reserved Font Name 'Reed'.", "Palm Mono", "Copyright (c) 2015, A. Person", true),
        ("Copyright (c) 2019 Oasis Corporation, with Reserved Font Name Dune Code", "Consul", "\u{a9} 2018 Oasis Corporation", false),
        ("Copyright 2015 Oasis Inc.", "Merchant Sans", "Copyright Oasis Inc. All rights reserved.", false),
        ("Copyright (c) 2014 Ryan L Oasis", "Symbols Mono", "Copyright (c) 2016, Ryan Oasis", true),
        ("Copyright 2020 The Oasis Mono Project Authors", "Palm Mono", "Copyright 2020 Palm", false),
    ] {
        let r = read(&[("copyright", copyright.into()), ("text", format!("{line}\n\n{OFL}"))], 0, family);
        assert_eq!(r.answer < NotClear, want, "{line} | {family} | {copyright}: {r:?}");
    }
}
/// Every font of the page with the licence text that lies beside it: free, and with the words that its maker keeps.
#[test]
fn the_fonts_of_the_page() {
    use fontgraft_core::{font::Font, json::Json, licence::of};
    let top = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let list = Json::read(&std::fs::read_to_string(format!("{top}/page/fonts/fonts.json")).unwrap()).unwrap();
    let mut seen = 0;
    for f in list.get("files").list() {
        // A stand-in lies only on the computer of the makers.
        let Some(file) = f.get("file").str() else { continue };
        let folder = file.split('/').next().unwrap();
        let text = list.get("licences").list().iter().filter_map(|l| l.get("file").str()).find(|l| l.starts_with(&format!("{folder}/"))).unwrap_or_else(|| panic!("{file} has no licence text"));
        let font = Font::open(std::sync::Arc::new(std::fs::read(format!("{top}/page/fonts/{file}")).unwrap()), 0).unwrap();
        let l = of(&font, &std::fs::read_to_string(format!("{top}/page/fonts/{text}")).unwrap());
        assert!(l.answer < NotClear, "{file}: {l:?}");
        for (family, word) in [("Kawkab", "Source"), ("Symbols Nerd", "Font Awesome"), ("Reem", "Josefin Sans"), ("Readex", "RevReading Lexend"), ("Source", "Source"), ("IBM Plex", "Plex")] {
            if font.family().starts_with(family) { assert!(l.reserved.iter().any(|w| w == word), "{file} keeps {word}: {:?}", l.reserved); }
        }
        seen += 1;
    }
    assert!(seen > 10);
}
/// Texts that somebody cut, mixed and filled with signs of all lengths: any answer is good, but never a stop.
#[test]
fn torn_texts_never_stop_the_reader() {
    let words = ["Copyright ", "copyright ©", "©", "(c)", "with Reserved Font Name ", "RFN", "\"", "\u{201C}", "\u{201D}", "'", "<", ">", "not containing either the words \"", "is a", ". ", "\n", "\n\n", "# ", "==== A ==== E000-F8FF ====\n", "==== ", " ====", "Licence: MIT", "licensed under the ", "MIT", "OFL", "SIL Open Font License", "GPL", "public domain", "خط", "é", "ﬁ", "\u{1F600}", "İ", "ß", "n't change", "no part ", "St. ", "2.0", ";", ",", " and ", " or ", " ", "Halberd", "all rights reserved", "https://", "you may not", "You may not use this file except in compliance with the License", "n\u{2019}t", "modify"];
    let mut x = 7u32;
    let mut next = |n: usize| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x as usize % n };
    for _ in 0..20000 {
        let mut text = |n: usize| (0..n).map(|_| words[next(words.len())]).collect::<String>();
        let t = vec![("licence", text(9)), ("copyright", text(9)), ("text", text(25)), ("name", text(3))];
        read(&t, 0, &t[3].1);
        let (head, all) = fontgraft_core::licence::sets(&t[2].1);
        assert_eq!(head.to_string() + &all.iter().map(|s| s.text).collect::<String>(), t[2].1, "cutting a text into its parts loses nothing");
    }
}

/// Found by a stranger with 28 invented fonts: a free licence in the first sentence, and a "but" in words that no list had foreseen, also in other languages.
/// So the licence field of a free font may hold only sentences that the reader knows.
#[test]
fn every_sentence_beside_a_free_licence_is_known() {
    let ofl = "This Font Software is licensed under the SIL Open Font License, Version 1.1.";
    let yours = format!("Copyright 2024 The Halberd Mono Project Authors\n\n{OFL}");
    let mut wrong = Vec::new();
    for l in [
        "OFL. Commercial use is not allowed without written permission.", "OFL. Commercial use requires a paid agreement with Halberd Type.", "OFL. Kommerzielle Nutzung und Veränderung sind untersagt.",
        "OFL. Toute modification est interdite.", "OFL. يُمنع تعديل الخط أو بيعه.", "OFL. Prohibida la modificación.", "OFL. Изменение шрифта запрещено.", "SIL Open Font License 1.1。改変・再配布を禁止します。",
        "OFL. Students and schools may use it freely, everybody else needs a licence from us.", "OFL. This copy is for the website halberd.example alone.", "OFL. Additional terms of Halberd Type apply.",
        "OFL. This permission ended on 1 January 2026.", "OFL. Written permission is needed before you change the letters.", "OFL. Web use only.", "OFL. See https://halberd.example/terms", "SIL Open Font License, web use excluded",
        "This font is licensed under the SIL Open Font License, everything else on request.",
    ] {
        let l = l.replace("OFL.", ofl);
        let r = read(&[("licence", l.clone()), ("copyright", "Copyright 2024 Halberd Type".into())], 0, "Halberd Mono");
        if r.answer != NotClear { wrong.push(format!("{l} -> {r:?}")); }
        // The same words, and the free licence only in the text beside the font.
        let rest = l.replace(ofl, "");
        if rest != l {
            let r = read(&[("licence", rest), ("copyright", "Copyright 2024 Halberd Type".into()), ("text", yours.clone())], 0, "Halberd Mono");
            if r.answer < NotClear { wrong.push(format!("beside: {l} -> {r:?}")); }
        }
    }
    // The same in the lines of the owner and in the description, where free text is normal.
    for (place, t) in [("copyright", "Copyright 2024 Halberd Type. Commercial use requires a licence."), ("description", "Kommerzielle Nutzung ist verboten."), ("trademark", "لا يجوز تعديل هذا الخط"), ("description", "You need our permission before you change it."), ("name", "HalberdMonoTrial-Regular"), ("name", "HalberdDemo")] {
        let r = read(&[("licence", ofl.into()), (place, t.into())], 0, "Halberd Mono");
        if r.answer < NotClear { wrong.push(format!("{place}: {t} -> {r:?}")); }
    }
    assert!(wrong.is_empty(), "{} wrongly allowed:\n{}", wrong.len(), wrong.join("\n"));
}
#[test]
fn a_no_in_arabic_is_a_no() {
    for l in ["جميع الحقوق محفوظة. لا يجوز تعديل هذا الخط ولا توزيعه.", "يُمنَع تعديل الخط", "تغيير الخط محظور"] {
        assert_eq!(read(&[("licence", l.into())], 0, "Halberd Mono").answer, Forbidden, "{l}");
    }
    assert_eq!(read(&[("licence", "يجوز تعديل هذا الخط".into())], 0, "Halberd Mono").answer, NotClear);
}
/// More ways in which real makers write it.
#[test]
fn free_ones_say_it_in_known_words() {
    for l in [
        "This Font Software is licensed under the SIL Open Font License, Version 1.1. This license is copied below, and is also available with an FAQ at: http://scripts.sil.org/OFL",
        "Copyright (c) 2009-2010, Oasis Science, Inc. (<www.oasis.example>) Copyright (c) 2014-2018 Palm Academy (<www.palm.example>), with Reserved Font Name Oasis_Main. This Font Software is licensed under the SIL Open Font License, Version 1.1. This license available with a FAQ at: http://scripts.sil.org/OFL",
        "Copyright (c) 2010-2013 by Oasis A. Person (http://www.oasis.example/) with Reserved Font Name \"Reed\". Licensed under the SIL Open Font License, Version 1.1 (http://scripts.sil.org/OFL).",
        "This Font Software is licensed under the SIL Open Font License, Version 1.1. See the file OFL.txt for the full text.",
        "This font is free software, released under the terms of the MIT License.",
    ] {
        let r = read(&[("licence", l.into()), ("copyright", "Copyright 2024 Oasis. All rights reserved.".into())], 0, "Oasis Mono");
        assert!(r.answer < NotClear, "{l} -> {r:?}");
    }
}
#[test]
fn names_kept_back_in_other_words() {
    let of = |t: &str| reserved(&format!("Copyright 2024 Halberd Type {t}\n\n{OFL}"));
    assert_eq!(of("with Reserved Font Quill, Halberd and Reed."), ["Halberd", "Quill", "Reed"]);
    assert_eq!(of("(Reserved Font Name Quill)"), ["Quill"]);
    assert_eq!(of("with the reserved names \"Quill\" and \"Reed\"."), ["Quill", "Reed"]);
    assert_eq!(names_kept("The Reserved Font Quill is ours.").0, ["Quill is ours"; 0]);
}
