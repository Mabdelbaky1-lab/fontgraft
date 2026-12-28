//! What a font says about its own licence. Four answers, each with the sentence that proves it.
//! The reader never guesses in favour of the user: what it does not know is "not clear".
use crate::font::Font;
use alloc::{format, string::{String, ToString}, vec::Vec};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {
    Allowed,
    NewName,
    NotClear,
    Forbidden,
}
impl Answer {
    pub fn code(self) -> &'static str {
        ["allowed", "allowed_with_new_name", "not_clear", "forbidden"][self as usize]
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Licence {
    pub answer: Answer,
    /// Short name of the licence, "" when it is not known.
    pub name: &'static str,
    /// The words that prove the answer, from the font or from the text beside it.
    pub proof: String,
    /// Where the words stand: "licence", "copyright", "trademark", "address", "description", "name" (of the font, or its version),
    /// "text" (given beside the font), "other_text" (given, but it belongs to another font), "embedding" or "".
    pub place: &'static str,
    pub reserved: Vec<String>,
    /// The old right to embed the font in documents, as a number and as a word.
    pub embedding: u16,
}
pub fn embedding_word(v: u16) -> &'static str {
    match v & 0xF { 0 => "free", 2 => "restricted", 4..=7 => "print_only", 8.. => "editable", _ => "not_clear" }
}

/// A known licence. `words`: how it is called. `links`: its own addresses. `full`: pieces that only its full text has, all of them together.
struct Known {
    name: &'static str,
    answer: Answer,
    words: &'static [&'static str],
    links: &'static [&'static str],
    full: &'static [&'static str],
}
const fn k(name: &'static str, answer: Answer, words: &'static [&'static str], links: &'static [&'static str], full: &'static [&'static str]) -> Known {
    Known { name, answer, words, links, full }
}
/// From strict to free, and the first one that fits counts. A strict licence fits when it is only mentioned. A free one fits only when the text really grants it, see `grants`.
const KNOWN: &[Known] = &[
    k("CC BY-ND", Answer::Forbidden, &["by-nd", "by-nc-nd", "noderivatives", "noderivs"], &[], &[]),
    k("CC BY-NC", Answer::NotClear, &["by-nc", "by-nc-sa", "noncommercial"], &[], &[]),
    k("OFL", Answer::Allowed, &["open font license", "open font licence", "sil ofl", "ofl", "scripts.sil.org/ofl", "openfontlicense.org"], &["scripts.sil.org/ofl", "openfontlicense.org", "openfontlicense.org/open-font-license-official-text", "opensource.org/licenses/ofl-1.1", "opensource.org/license/ofl-1-1"],
        &["permission is hereby granted, free of charge, to any person obtaining a copy of the font software", "neither the font software nor any of its individual components"]),
    k("Bitstream Vera", Answer::NewName, &["bitstream vera"], &[], &["bitstream vera is a trademark", "permission is hereby granted, free of charge"]),
    k("Ubuntu Font Licence", Answer::NewName, &["ubuntu font licence", "ubuntu font license"], &[], &["ubuntu font licence version", "permission is hereby granted, free of charge"]),
    k("GUST", Answer::NewName, &["gust font license", "gust font licence"], &["gust.org.pl/fonts/licenses/gust-font-license.txt"], &[]),
    k("IPA", Answer::NotClear, &["ipa font license"], &[], &[]),
    k("GPL", Answer::NotClear, &["general public license", "general public licence", "gnu gpl", "gpl", "gplv2", "gplv3"], &[], &[]),
    k("CC BY-SA", Answer::NotClear, &["by-sa", "sharealike"], &[], &[]),
    k("Apache 2.0", Answer::Allowed, &["apache license", "apache licence", "apache.org/licenses/license-2.0", "apache-2.0", "apache 2.0"], &["apache.org/licenses/license-2.0"], &["terms and conditions for use, reproduction, and distribution", "grant of copyright license"]),
    k("CC BY", Answer::Allowed, &["creativecommons.org/licenses/by/", "cc by 4.0", "cc-by-4.0", "cc by 3.0", "creative commons attribution 4.0"], &["creativecommons.org/licenses/by/4.0", "creativecommons.org/licenses/by/3.0"],
        &["creative commons attribution 4.0 international public license", "produce, reproduce, and share adapted material"]),
    k("MIT", Answer::Allowed, &["mit license", "mit licence"], &["opensource.org/licenses/mit", "opensource.org/license/mit", "mit-license.org"], &["permission is hereby granted, free of charge, to any person obtaining a copy of this software"]),
    k("BSD", Answer::Allowed, &["bsd license", "bsd licence", "bsd-3-clause", "bsd-2-clause"], &["opensource.org/licenses/bsd-3-clause", "opensource.org/licenses/bsd-2-clause"], &["redistribution and use in source and binary forms, with or without modification, are permitted"]),
    k("WTFPL", Answer::Allowed, &["wtfpl"], &["wtfpl.net", "wtfpl.net/about"], &[]),
    k("M+", Answer::Allowed, &[], &[], &["unlimited permission is granted to use, copy, and distribute"]),
    k("CC0", Answer::Allowed, &["cc0", "creativecommons.org/publicdomain/zero/"], &["creativecommons.org/publicdomain/zero/1.0"], &["cc0 1.0 universal", "affirmer"]),
    k("Unlicense", Answer::Allowed, &["unlicense"], &["unlicense.org"], &["this is free and unencumbered software released into the public domain"]),
    k("public domain", Answer::Allowed, &["public domain"], &[], &[]),
];
/// Pieces of sentences that forbid changes.
const NEVER: &[&str] = &[
    "may not modify", "may not be modified", "must not be modified", "must not modify", "shall not modify", "not to modify", "cannot be modified", "may not alter", "may not be altered", "may not copy",
    "may not be copied", "not be altered or", "do not modify", "may not adapt", "may not change", "may not be changed", "must not be changed", "may not translate", "no changes", "no modification", "not allowed to modify",
    "modify, adapt", "adapt, translate", "reverse engineer", "derivative works are not", "no derivative", "any other use is prohibited", "you may not",
];
/// Words that turn the meaning of a sentence that names a free licence.
const TURN: &[&str] = &["not", "nor", "never", "no longer", "unlike", "except", "will be", "would be", "instead", "like", "similar to", "based on", "based upon", "derived from", "formerly", "until", "other than", "replaces", "trial", "companion", "if"];
/// Words of fonts that are sold or lent. Beside them a free licence is not believed without a person who looks.
const SOLD: &[&str] = &["eula", "end user license", "end user licence", "end-user license", "end-user licence", "trial", "evaluation", "personal use", "non-commercial", "noncommercial", "commercial font", "commercial license", "commercial licence", "commercial version", "must be bought", "must be purchased", "other rights reserved", "license request", "license requests", "desktop license", "desktop licence", "one user", "per user",
    "proprietary", "confidential", "unpublished", "unauthorized", "unauthorised", "shareware", "purchase", "purchased", "buy", "bought", "sold separately", "customer", "customers", "registered users", "licensee", "license agreement", "licence agreement", "internal use", "own use", "one project", "ask us", "ask me", "ask first", "payment", "pay for", "paid version", "paid license", "paid licence", "subscription", "subscribers", "is commercial", "are commercial", "commons clause", "does not grant to you", "right to sell",
    "not be redistributed", "not redistribute", "not for redistribution", "no redistribution", "not be distributed", "not distribute", "not be shared", "not share", "does not apply", "do not apply", "not covered by", "not included in this license", "not included in this licence"];
/// The same for the name of a font and its version: there these words mean that it is only a sample.
const SAMPLE: &[&str] = &["demo", "tryout", "sample", "personal", "unlicensed"];
/// Sentences out of the texts of free licences that sound like a "no" and are none, each with words that must stand in the same text: alone they excuse nothing.
/// (Those of the OFL are compared with its whole text.)
const EXCUSED: &[(&str, &str)] = &[
    ("except in compliance with the license", "apache license"), ("modify the license", "apache license"), ("any separate license agreement you may have executed with licensor", "grant of copyright license"),
    ("you may not offer or impose any additional or different terms", "public license"), ("where exceptions and limitations apply", "public license"), ("creative commons does not authorize the use of the trademark", "public license"),
    ("for any purpose, commercial or non-commercial", "unencumbered software released into the public domain"),
];
/// The same in other languages, as pieces of words (small letters, Arabic without its marks).
const ELSEWHERE: &[&str] = &["verboten", "untersagt", "nicht gestattet", "nicht erlaubt", "kommerziell", "interdit", "commerciale", "prohibid", "proibid", "vietat", "comercial", "запрещ", "коммерч",
    "ممنوع", "يمنع", "يحظر", "محظور", "لا يجوز", "لا يسمح", "غير مسموح", "غير تجاري", "غير التجاري", "禁止", "不得", "금지"];
/// "Not allowed" and "change" in Arabic: together in one sentence they forbid the change.
const NEVER_AR: (&[&str], &[&str]) = (&["ممنوع", "يمنع", "يحظر", "محظور", "لا يجوز", "لا يسمح", "غير مسموح"], &["تعديل", "تغيير", "تحوير", "تعدل", "تغير"]);
/// The words of a notice such as "This Font Software is licensed under the SIL Open Font License, Version 1.1. This license is available with a FAQ at ...".
/// No list of forbidding words is ever complete, so in the licence field of a font a sentence counts as harmless only when ALL its words stand here.
const NOTICE: &[&str] = &["this", "these", "the", "a", "an", "font", "fonts", "software", "typeface", "typefaces", "family", "code", "mono", "it", "its", "is", "are", "be", "was", "has", "been", "licensed", "licenced", "license", "licence", "licensing", "released", "distributed", "available", "published", "provided",
    "under", "with", "without", "as", "on", "at", "in", "of", "or", "and", "by", "to", "also", "copied", "below", "above", "here", "inside", "see", "read", "please", "visit", "file", "files", "text", "txt", "full", "complete", "copy", "terms", "conditions", "details", "information", "more", "faq",
    "basis", "warranty", "warranties", "any", "kind", "either", "express", "implied", "for", "specific", "language", "permissions", "limitations", "governing", "your", "use", "version", "later", "all", "rights", "reserved", "copyright", "notice",
    "sil", "international", "open", "ofl", "free", "apache", "mit", "bsd", "cc", "cc0", "zero", "universal", "creative", "commons", "attribution", "public", "domain", "dedication", "gust", "wtfpl", "unlicense", "permissive", "source", "faqs", "v"];
/// More words, when the sentence says "anything" or "any purpose": "You may use it for commercial projects, open source projects, or anything really."
const GENEROUS: &[&str] = &["you", "can", "may", "anything", "purpose", "really", "almost", "want", "commercial", "project", "projects", "gpl", "friendly", "icon", "icons", "collection", "web", "desktop", "both"];
const KNOWN_PLACES: &[&str] = &["scripts.sil.org/", "openfontlicense.org", "sil.org", "apache.org/licenses", "opensource.org/licens", "creativecommons.org/", "mit-license.org", "unlicense.org", "wtfpl.net", "gust.org.pl/"];

/// "Is licensed under ...": only such words before the name of a licence grant something.
const GIVES: &[&str] = &["licensed under", "licenced under", "released under", "distributed under", "available under", "published under", "provided under", "is under", "are under", "license:", "licence:", "licensed with"];
/// After the name of the licence: words that take a part of it back, "for non-profit use", "to our customers", "but ...".
const ONLY_FOR: &[&str] = &["for", "to", "but", "only", "provided", "unless", "when", "while", "as long as"];
const GIVES_AWAY: &[&str] = &["is in", "are in", "released into", "released to", "dedicated to", "placed in", "placed into", "given to"];
const NOT_THE_FONT: &[&str] = &["program", "programs", "tool", "tools", "editor", "hinting", "script", "scripts", "other", "others", "another", "some", "part", "parts", "portions", "icons", "documentation", "docs", "website", "site", "css", "examples", "tests",
    "the code", "all code", "this code", "our code", "the source code", "source of", "sources", "which", "whose", "made with", "made using", "built with", "created with", "contains", "includes", "glyphs from", "letters from", "characters from", "signs from", "taken from"];

/// Small letters, without changing the length of the text.
fn low(s: &str) -> String {
    s.chars().map(|c| c.to_ascii_lowercase()).collect()
}
/// Small letters of every script, and Arabic without the marks that nobody has to write.
fn bare(s: &str) -> String {
    s.chars().filter(|c| !matches!(c, '\u{640}' | '\u{64B}'..='\u{652}')).flat_map(char::to_lowercase).collect()
}
/// "HalberdMonoTrial" -> "Halberd Mono Trial"
fn uncamel(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        if c.is_uppercase() && o.chars().last().is_some_and(char::is_lowercase) { o.push(' '); }
        o.push(c);
    }
    o
}
/// All kinds of blanks, also many of them, become one.
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn part_of_word(c: char) -> bool {
    c.is_alphanumeric()
}
/// Finds whole words only: "mit license" does not stand in "submit license".
fn words_at(s: &str, w: &str) -> Vec<usize> {
    let (first, last) = (w.chars().next().is_some_and(part_of_word), w.chars().last().is_some_and(part_of_word));
    s.match_indices(w).map(|x| x.0).filter(|i| !(first && s[..*i].chars().last().is_some_and(part_of_word)) && !(last && s[i + w.len()..].chars().next().is_some_and(part_of_word))).collect()
}
fn word_at(s: &str, w: &str) -> Option<usize> {
    words_at(s, w).first().copied()
}
fn any_word(s: &str, words: &[&str]) -> bool {
    words.iter().any(|w| word_at(s, w).is_some())
}
/// The sentences of a text. An empty line ends one, a single new line does not.
fn sentences(s: &str) -> Vec<String> {
    let s = s.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = Vec::new();
    let mut now = String::new();
    for line in s.split('\n') {
        if line.trim().is_empty() { out.push(core::mem::take(&mut now)); continue; }
        // A heading stands alone, also without a dot: "# Fonts: Apache 2.0".
        let heading = line.trim_start().starts_with('#');
        if heading { out.push(core::mem::take(&mut now)); }
        for w in line.split_whitespace() {
            if !now.is_empty() { now.push(' '); }
            now.push_str(w);
            if w.ends_with(['.', '!', '?', ';']) { out.push(core::mem::take(&mut now)); }
        }
        if heading { out.push(core::mem::take(&mut now)); }
    }
    out.push(now);
    out.retain(|x| !x.trim().is_empty());
    out
}
fn short(s: &str) -> String {
    let s = one_line(s);
    if s.chars().count() > 400 { s.chars().take(400).collect::<String>() + " …" } else { s }
}
fn link(s: &str) -> String {
    let s = low(s.trim());
    let s = s.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_end_matches(['/', '.']);
    s.trim_end_matches("/legalcode").trim_end_matches("/deed.en").trim_end_matches(".html").trim_end_matches(".txt").trim_end_matches('/').into()
}
/// What stands before the name of a licence in a sentence (small letters), without "the", "SIL" and the like. And what stands after it.
fn around<'a>(s: &'a str, l: &'a Known) -> impl Iterator<Item = (&'a str, &'a str)> {
    let short_names: &[&str] = if l.name == "MIT" { &["mit"] } else { &[] };
    l.words.iter().chain(short_names).filter_map(move |w| {
        let i = word_at(s, w)?;
        let mut before = s[..i].trim_end();
        loop {
            let old = before;
            before = before.trim_end_matches([' ', '"', '\'', '(', '\u{201C}', '\u{2018}']).trim_end_matches("https://").trim_end_matches("http://").trim_end_matches("www.");
            for f in ["the", "sil", "a", "an", "gnu", "terms of", "conditions of", "terms and", "permissive", "free", "open source"] {
                if let Some(x) = before.strip_suffix(f) { if !x.chars().last().is_some_and(part_of_word) { before = x; } }
            }
            if before == old { return Some((before, &s[i + w.len()..])); }
        }
    })
}
/// Who is given under this licence: "this font is" in "This font is licensed under the MIT License".
fn subjects<'a>(s: &'a str, l: &'a Known) -> Vec<&'a str> {
    let verbs = if l.name == "public domain" { GIVES_AWAY } else { GIVES };
    around(s, l).flat_map(|(before, _)| verbs.iter().filter_map(move |v| before.strip_suffix(v)).map(|x| x.trim())).collect()
}
/// Does this sentence (small letters) give the font under this licence? A name alone, or "This font is licensed under NAME", nothing else.
fn grants(s: &str, l: &Known) -> bool {
    if any_word(s, TURN) { return false; }
    around(s, l).any(|(before, after)| before.is_empty() && {
        // The name alone: after it only a version, an address or the word "licence".
        let rest: Vec<&str> = after.split_whitespace().map(|x| x.trim_matches(|c: char| !c.is_alphanumeric())).filter(|x| !x.is_empty()).collect();
        rest.len() <= 8 && rest.iter().all(|x| x.starts_with(|c: char| c.is_ascii_digit()) || x.contains('/') || ["version", "v1", "v2", "ofl", "mit", "license", "licence", "or", "later", "only"].contains(x) || x.starts_with("v1.") || x.starts_with("v2."))
    }) || !around(s, l).any(|(_, after)| any_word(after, ONLY_FOR)) && subjects(s, l).iter().any(|x| !any_word(x, NOT_THE_FONT) && (x.is_empty() || any_word(x, &["font", "fonts", "typeface", "typefaces", "family", "this", "it", "they", "copyright", "mono", "code"])))
}
/// Is this a whole licence text, or a sentence that gives the font under this licence, or its own address? Returns the words that prove it.
fn granted(t: &str, l: &Known) -> Option<String> {
    let s = sentences(t);
    if let Some(x) = s.iter().find(|x| grants(&low(x), l)) { return Some(short(x)); }
    if !t.trim().contains(char::is_whitespace) && l.links.contains(&link(t).as_str()) { return Some(short(t)); }
    // "The scripts are under the MIT License", and then its whole text: that is not the licence of the font.
    if s.iter().any(|x| subjects(&low(x), l).iter().any(|x| any_word(x, NOT_THE_FONT))) { return None; }
    let all = low(&one_line(t));
    if !l.full.is_empty() && l.full.iter().all(|f| all.contains(f)) {
        return Some(s.iter().find(|x| low(x).contains(&l.full[0][..l.full[0].len().min(40)])).map_or_else(|| short(l.full[0]), |x| short(x)));
    }
    None
}
fn mentioned(t: &str, l: &Known) -> Option<String> {
    sentences(t).into_iter().find(|x| {
        let mut s = low(x);
        // "GPL friendly" is praise, not a licence.
        for w in ["gpl friendly", "gpl-friendly", "gpl compatible", "gpl-compatible", "compatible with the gpl", "compatible with the gnu gpl"] { s = s.replace(w, ""); }
        any_word(&s, l.words)
    }).map(|x| short(&x))
}
/// Is this sentence (small letters) out of a free licence that stands in this text?
fn excused(s: &str, t: &str) -> bool {
    EXCUSED.iter().any(|(w, with)| s.contains(w) && low(&one_line(t)).contains(with)) || from_ofl(s)
}
/// The first sentence that forbids changes. Sentences of the known licences themselves do not count.
fn refusal(t: &str) -> Option<String> {
    sentences(t).into_iter().find(|x| {
        let s = low(x);
        let hit = NEVER.iter().any(|w| s.contains(w)) || any_word(&s, &["forbidden", "prohibited", "not permitted", "not allowed"]) && ["modif", "alter", "chang", "adapt", "derivative"].iter().any(|w| s.contains(w));
        let b = bare(x);
        hit && !excused(&s, t) || NEVER_AR.0.iter().any(|w| b.contains(w)) && NEVER_AR.1.iter().any(|w| b.contains(w))
    }).map(|x| short(&x))
}
/// A line of an owner. Its names are free text.
fn of_an_owner(s: &str) -> bool {
    s.contains("(c) ") || s.contains('©') || s.contains("reserved font name")
        || words_at(s, "copyright").iter().any(|i| { let r = s[i + 9..].trim_start(); r.starts_with(|c: char| c.is_ascii_digit()) || r.starts_with("by ") || r.starts_with("the ") })
}
/// Does this sentence (small letters) out of the text `t` say nothing but what every free licence says?
fn harmless(s: &str, t: &str, family: &[String]) -> bool {
    let generous = any_word(s, &["anything", "any purpose"]);
    of_an_owner(s) || excused(s, t) || s.split_whitespace().all(|w| {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        if w.contains('/') || w.contains("www.") { return KNOWN_PLACES.iter().any(|p| link(w).starts_with(p)); }
        w.split(|c: char| !c.is_alphanumeric()).all(|w| w.is_empty() || w.chars().all(|c| c.is_ascii_digit()) || NOTICE.contains(&w) || generous && GENEROUS.contains(&w) || family.iter().any(|f| f == w))
    })
}
/// Is a whole licence in this text, other than the OFL? Such a text is long and is read with the lists of words.
fn whole_text(t: &str) -> bool {
    let all = low(&one_line(t));
    KNOWN.iter().any(|l| l.name != "OFL" && !l.full.is_empty() && l.full.iter().all(|f| all.contains(f)))
}
/// The first sentence in the licence field of a font that is not harmless.
fn strange(t: &str, family: &[String]) -> Option<String> {
    if whole_text(t) { return None; }
    let mut all: Vec<String> = Vec::new();
    for x in sentences(t) {
        // "Copyright 2024 by A. Person" is one sentence.
        match all.last_mut() { Some(l) if of_an_owner(&low(l)) && l.trim_end_matches('.').rsplit(' ').next().is_some_and(|w| w.chars().count() == 1) => { l.push(' '); l.push_str(&x); } _ => all.push(x) }
    }
    all.into_iter().find(|x| { let s = low(x); !harmless(&s, t, family) || limits(&s) && !excused(&s, t) }).map(|x| short(&x))
}
/// "Commercial use requires a licence", "only with our permission": in a sentence (small letters) that is not out of a licence.
fn limits(s: &str) -> bool {
    any_word(s, &["not", "no", "only", "need", "needs", "needed", "require", "requires", "required", "without", "unless", "except", "ask"]) && any_word(s, &["commercial", "commercially", "permission", "licence", "license", "modify", "modification", "modifications", "redistribute"])
        && !s.contains("warranties or conditions")
}
/// The same in the lines of the owner and in the description, where free text is normal.
fn limited(t: &str) -> Option<String> {
    if whole_text(t) { return None; }
    sentences(t).into_iter().find(|x| { let s = low(x); limits(&s) && !excused(&s, t) }).map(|x| short(&x))
}
/// The first sentence with a "no" shortly before a word for a change, in any other form: "must not be altered", "no part of it may be changed".
/// It is not enough to call a font forbidden, but enough not to believe a free licence.
fn soft_no(t: &str) -> Option<String> {
    sentences(t).into_iter().find(|x| {
        let s = low(x).replace("n't", " not").replace("n\u{2019}t", " not").replace("cannot", "can not");
        let w: Vec<&str> = s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        let no = |w: &&str| ["not", "never", "no", "nor", "neither", "nobody"].contains(w);
        w.iter().enumerate().any(|(i, x)| ["modif", "alter", "chang", "adapt", "edit", "deriv", "convert", "rework"].iter().any(|v| x.starts_with(v)) && !x.starts_with("alternat") && !x.starts_with("edition") && !x.starts_with("editor")
            && (w[i.saturating_sub(3)..i].iter().any(no) || ["no part", "no one", "nobody", "none of"].iter().any(|n| s.contains(n)))) && !excused(&low(x), t)
    }).map(|x| short(&x))
}
/// The first sentence that sounds like a font that is sold or lent.
fn doubt(t: &str) -> Option<String> {
    sentences(t).into_iter().find(|x| { let s = low(x); let b = bare(x); ELSEWHERE.iter().any(|w| b.contains(w)) || (any_word(&s, SOLD) || s.contains("rights reserved") && any_word(&s, &["not", "unlike", "except", "only"])) && !excused(&s, t) }).map(|x| short(&x))
}
fn from_ofl(s: &str) -> bool {
    s.len() > 30 && low(&one_line(OFL)).contains(s)
}

/// A piece of a licence text for one set of icons: "==== Codicons 0.0.45 ==== EA60-EC84 ====", and everything up to the next such line.
pub struct Set<'a> {
    pub name: &'a str,
    /// `None`: it belongs to the whole font.
    pub chars: Option<Vec<(u32, u32)>>,
    pub text: &'a str,
}
/// The text before the first set, and the sets. Most licence texts have none.
pub fn sets(t: &str) -> (&str, Vec<Set<'_>>) {
    let head = |l: &str| -> Option<(usize, usize, usize, usize)> {
        let l = l.trim_end();
        let (a, z) = (l.strip_prefix("==== ")?, l.strip_suffix(" ====")?);
        let i = a.find(" ==== ")? + 5;
        (i + 6 < z.len()).then_some((5, i, i + 6, z.len()))
    };
    let mut at: Vec<usize> = Vec::new();
    let mut p = 0;
    for l in t.split_inclusive('\n') {
        if head(l).is_some() { at.push(p); }
        p += l.len();
    }
    let sets = at.iter().enumerate().filter_map(|(k, a)| {
        let text = &t[*a..at.get(k + 1).copied().unwrap_or(t.len())];
        let line = text.lines().next()?;
        let (a, b, c, d) = head(line)?;
        // Characters that cannot be read: then it counts for the whole font, so nothing is left out by mistake.
        Some(Set { name: line[a..b].trim(), chars: crate::api::ranges(&line[c..d]).filter(|r| !r.is_empty()), text })
    }).collect();
    (&t[..at.first().copied().unwrap_or(t.len())], sets)
}
type Said = (Answer, &'static str, String);
/// What one text says, whoever it belongs to: the answer, the name of the licence, the words that prove it. `None`: no licence is given in it.
fn says(t: &str) -> Option<Said> {
    // The line of a list: "Licence: MIT and OFL-1.1".
    let line = t.lines().find(|l| l.starts_with("Licence: "));
    let given = |n: &Known| granted(t, n).or_else(|| line.filter(|l| { let l = low(l); any_word(&l, n.words) || n.name == "MIT" && any_word(&l, &["mit"]) }).map(short));
    let (n, proof) = KNOWN.iter().find_map(|n| if n.answer < Answer::NotClear { given(n) } else { mentioned(t, n) }.map(|p| (n, p)))?;
    let mut out = (n.answer, n.name, proof);
    // A list of parts can name a stricter licence than the one of its first page.
    if let Some(m) = KNOWN.iter().find(|m| mentioned(t, m).is_some()) { (out.0, out.1) = (out.0.max(m.answer), m.name); }
    if out.0 < Answer::NotClear {
        if let Some(s) = doubt(t).or_else(|| refusal(t)) { (out.0, out.2) = (Answer::NotClear, s); }
    }
    Some(out)
}
/// The place in the list of licences: a small number is a strict one.
fn rank(n: &str) -> usize {
    KNOWN.iter().position(|k| k.name == n).unwrap_or(0)
}
/// The same for a text with parts: each is read by itself, the strictest answer counts, and the name of the strictest licence.
fn all_say(t: &str) -> Option<Said> {
    let parts = sets(t).1;
    if parts.is_empty() { return says(t); }
    parts.iter().map(|s| { let t = s.text.split_once('\n').map_or("", |x| x.1); says(t).unwrap_or_else(|| (Answer::NotClear, "", short(t))) }).reduce(|a, b| {
        let name = if rank(b.1) < rank(a.1) { b.1 } else { a.1 };
        if b.0 > a.0 || b.0 == a.0 && name != a.1 { (b.0, name, b.2) } else { (a.0, name, a.2) }
    })
}

/// The lines of a licence file that name an owner.
pub fn copyrights(s: &str) -> Vec<String> {
    s.lines().map(|l| l.trim()).filter(|l| {
        let c = low(l);
        let named = c.strip_prefix("copyright ").is_some_and(|r| !["holder", "notice", "and ", "owner", "statement", "license", "law", "<", "[", "(c) <", "or "].iter().any(|w| r.starts_with(w)));
        // "(c) You must retain ..." is the third point of a list in the Apache licence, not an owner.
        let year = l.as_bytes().windows(4).any(|w| (w.starts_with(b"19") || w.starts_with(b"20")) && w.iter().all(u8::is_ascii_digit));
        let point = c.starts_with("(c) ") && !year && !c.starts_with("(c) by ") && (c.starts_with("(c) you ") || l[4..].trim_start().starts_with(char::is_lowercase));
        named || !point && ["(c) ", "© ", "digitized data copyright"].iter().any(|w| c.starts_with(w))
    }).map(|l| if l.len() > 2000 { l.chars().take(1000).collect() } else { l.to_string() }).collect()
}
/// Words that many owners and fonts share. They prove nothing.
const COMMON: &[&str] = &["copyright", "c", "the", "project", "authors", "author", "contributors", "team", "and", "by", "of", "all", "rights", "reserved", "inc", "incorporated", "corp", "corporation", "ltd", "llc", "gmbh", "co", "company", "font", "fonts", "type", "foundry", "studio", "mono", "code", "sans", "serif", "pro", "text", "digitized", "data", "with", "name", "regular", "bold", "light", "medium", "thin", "italic", "semibold", "arabic", "s", "a", "l"];
fn telling(s: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for w in s.split_whitespace().filter(|w| !w.contains("://") && !w.contains('@')) {
        v.extend(w.split(|c: char| !c.is_alphanumeric()).map(|x| x.to_lowercase()).filter(|x| !x.is_empty() && !x.chars().all(|c| c.is_ascii_digit()) && !COMMON.contains(&x.as_str())));
    }
    v
}
/// The single statements in lines of copyright: "Copyright 2015 A. Copyright 2010 B, with Reserved Font Name C" are two.
fn statements(s: &str) -> Vec<String> {
    let s = one_line(&s.replace('©', " copyright ").replace("(c)", " ").replace("(C)", " "));
    let l = low(&s);
    let mut at: Vec<usize> = l.match_indices("copyright").map(|x| x.0).collect();
    at.push(s.len());
    let first = [0, at[0]];
    first.windows(2).chain(at.windows(2)).map(|w| s[w[0]..w[1]].trim_start_matches(|c: char| !c.is_alphanumeric()).to_string()).filter(|x| !telling(owner(x)).is_empty()).collect()
}
fn owner(s: &str) -> &str {
    let l = low(s);
    // A dot ends the name of an owner, but not after an initial: "A. Person".
    let dot = l.match_indices(". ").map(|x| x.0).find(|i| l[..*i].rsplit(|c: char| !c.is_alphanumeric()).next().is_some_and(|w| w.len() > 1));
    &s[..["with reserved", "with rfn", "reserved font name", "all rights", " is a trademark"].iter().filter_map(|w| l.find(w)).chain(dot).min().unwrap_or(s.len())]
}
fn plain_words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect()
}
/// Does a licence text belong to this font? One statement of its owners must name the font, or keep a name that the font has, or come from the same owner.
/// The same owner is not enough when he speaks about another font, or when the font says "all rights reserved": large firms give one font away and sell the next.
pub fn belongs(text: &str, family: &str, copyright: &str) -> bool {
    let within = |a: &[String], b: &[String]| !a.is_empty() && a.iter().all(|x| b.contains(x));
    let mut name = plain_words(family);
    while name.len() > 1 && name.last().is_some_and(|w| ["regular", "bold", "light", "medium", "thin", "italic", "semibold", "extrabold", "extralight", "black", "retina", "book", "nerd", "font", "propo", "nf", "nfm", "nfp", "vf", "variable"].contains(&w.as_str())) { name.pop(); }
    let (whole, own, closed) = (name.concat(), telling(&name.join(" ")), low(copyright).contains("all rights reserved"));
    let ours: Vec<Vec<String>> = statements(copyright).iter().map(|s| telling(owner(s))).collect();
    if own.is_empty() { return false; }
    statements(&copyrights(text).join("\n")).iter().any(|s| {
        let w = plain_words(owner(s));
        if (0..w.len()).any(|i| (i + 1..=w.len().min(i + 6)).any(|k| w[i..k].concat() == whole)) && (name.len() > 1 || w.iter().any(|x| x == "project" || x == "font" || x == "authors")) { return true; }
        let kept = reserved(s);
        if !kept.is_empty() || low(s).contains("reserved font name") { return kept.iter().any(|k| telling(k).iter().any(|x| own.contains(x))); }
        let theirs = telling(owner(s));
        !closed && ours.iter().any(|o| within(o, &theirs) || within(&theirs, o))
    })
}

/// The names that a licence keeps for itself: with Reserved Font Name "Example Mono".
pub fn reserved(s: &str) -> Vec<String> {
    names_kept(s).0
}
/// The words that a licence of the old kind keeps in its own sentence: names "not containing either the words "Bitstream" or the word "Vera"".
fn words_kept(s: &str) -> Vec<String> {
    sentences(s).iter().filter_map(|x| x.find("not containing").map(|i| x[i..].replace(['\u{201C}', '\u{201D}'], "\""))).flat_map(|x| x.split('"').skip(1).step_by(2).map(|w| w.trim().to_string()).collect::<Vec<_>>()).filter(|w| !w.is_empty() && w.len() < 40).collect()
}
/// The names, and whether a line speaks of a reserved name that could not be read.
pub fn names_kept(s: &str) -> (Vec<String>, bool) {
    // Many blanks become one; a new line stays, because a name can end there.
    let mut n = String::new();
    for c in s.chars() {
        let c = if c == '\n' || c == '\r' { '\n' } else if c.is_whitespace() { ' ' } else { c };
        match (n.chars().last(), c) { (Some(' '), ' ') | (Some('\n'), ' ' | '\n') => {} (Some(' '), '\n') => { n.pop(); n.push('\n'); } _ => n.push(c) }
    }
    let l: String = n.chars().map(|c| if c == '\n' { ' ' } else { c.to_ascii_lowercase() }).collect();
    let quote = |c: char| matches!(c, '"' | '\u{201C}' | '\u{201D}' | '\u{2018}' | '\u{2019}' | '\'' | '\u{AB}' | '\u{BB}');
    let (mut v, mut unread) = (Vec::new(), false);
    let mut at: Vec<(usize, usize)> = l.match_indices("reserved font name").map(|x| (x.0, 18)).chain(words_at(&l, "rfn").into_iter().map(|i| (i, 3))).collect();
    // "with Reserved Font Quill and Reed", "with the reserved names Quill and Reed"
    at.extend(l.match_indices("with reserved font ").filter(|x| !l[x.0 + 19..].trim_start().starts_with("name")).map(|x| (x.0 + 5, 13)));
    at.extend(l.match_indices("reserved name").map(|x| (x.0, 13)).filter(|x| ["with", "with the"].iter().any(|w| l[..x.0].trim_end().ends_with(w))));
    at.sort();
    for (i, len) in at {
        let before = l[..i].trim_end();
        let mut from = i + len;
        for tail in ["(s)", "s"] { if l[from..].starts_with(tail) { from += tail.len(); break; } }
        let rest = &n[from..];
        let mut found: Vec<String> = Vec::new();
        // "Halberd is a Reserved Font Name"
        let of = ["is a", "are", "is"].iter().find_map(|w| before.strip_suffix(w).filter(|x| x.ends_with(' ')));
        if let Some(b) = of {
            let start = b.rfind([';', ',', ':']).into_iter().chain(b.rfind(". ")).chain(n[..b.len()].rfind('\n')).max().map_or(0, |x| x + 1);
            split_names(&n[start..b.len()], &mut found);
        } else {
            let line = &l[n[..i].rfind('\n').map_or(0, |x| x + 1)..i];
            let direct = (line.contains("copyright") || line.contains('©')) && !before.ends_with("the") || before.ends_with("with") || before.ends_with("with the") || before.ends_with("with a") || rest.trim_start().starts_with(':');
            // The licence itself explains the words, and its empty form has a place for a name: both keep nothing.
            if !direct || low(rest).trim_start_matches(quote).trim_start().starts_with("refers") || rest.trim_start().starts_with("<Reserved") || rest.trim_start().starts_with("<reserved") { continue; }
            let rest = rest.trim_start_matches([' ', '\n', ':', ',']);
            let rest = &rest[..rest.find('\n').unwrap_or(rest.len())];
            // A sign that stands inside a word, as in O'Quill, is no quotation mark.
            let marks: Vec<(usize, char)> = rest.char_indices().filter(|(i, c)| quote(*c) && !(rest[..*i].chars().last().is_some_and(part_of_word) && rest[i + c.len_utf8()..].chars().next().is_some_and(part_of_word))).collect();
            if rest.starts_with('<') {
                // "< Palm >" is a name, "<Name>" is the empty form of the licence.
                let all: Vec<&str> = rest.split(['<', '>']).skip(1).step_by(2).map(|x| x.trim()).collect();
                found.extend(all.iter().filter(|x| { let x = low(x); !x.is_empty() && !x.ends_with("name") && !x.ends_with("names") && !x.contains("url") }).map(|x| x.to_string()));
                if found.is_empty() { continue; }
            } else if marks.len() > 1 {
                found.extend(marks.chunks(2).filter(|c| c.len() == 2).map(|c| rest[c[0].0 + c[0].1.len_utf8()..c[1].0].trim().trim_end_matches(['.', ',']).to_string()));
            } else {
                split_names(rest, &mut found);
            }
        }
        for x in &mut found { if !x.contains('(') { *x = x.trim_end_matches([')', '.', ' ']).to_string(); } }
        found.retain(|x| x.chars().any(|c| c.is_alphanumeric()) && x.len() < 60 && !x.starts_with('<'));
        if found.is_empty() { unread = true; }
        v.extend(found);
    }
    v.sort();
    v.dedup();
    (v, unread)
}
/// "Palm, Dune and St. Oasis 2.0. All good" -> Palm, Dune, St. Oasis
fn split_names(s: &str, out: &mut Vec<String>) {
    let b = s.trim();
    // A dot ends the names, but not after a short word such as "St." and not inside a number.
    let end = b.char_indices().find(|(i, c)| match c {
        '(' | ';' => true,
        '.' => { let last = b[..*i].rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or(""); let next = b[i + 1..].chars().next(); !(next.is_some_and(part_of_word) || next == Some(' ') && last.chars().count() < 4 && last.chars().next().is_some_and(char::is_uppercase)) }
        _ => false,
    }).map_or(b.len(), |x| x.0);
    for x in b[..end].split([',', '&']).flat_map(|x| x.split(" and ")).flat_map(|x| x.split(" or ")) {
        let x = x.trim().trim_start_matches("and ").trim_start_matches("or ");
        let x = x.trim_matches(['"', '\'', '\u{201C}', '\u{201D}', '\u{2018}', '\u{2019}', ' ']);
        // "Halberd 2.0" keeps "Halberd".
        let cut = x.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ');
        let x = if cut.is_empty() || x.ends_with('.') { x } else { cut };
        if !x.is_empty() { out.push(x.to_string()); }
    }
}
/// Reads the texts of a licence. Each comes with the name of its place; "text" is a file that lay beside the font. A place can stand there more than once.
/// "Allowed" needs two things: the licence is really given (`granted`), and nothing in the font speaks against it.
pub fn read(texts: &[(&'static str, String)], embedding: u16, family: &str) -> Licence {
    type Texts<'a> = Vec<&'a (&'static str, String)>;
    let mut l = Licence { answer: Answer::NotClear, name: "", proof: String::new(), place: "", reserved: Vec::new(), embedding };
    let mut unread = None;
    for (p, t) in texts {
        let (names, bad) = names_kept(t);
        l.reserved.extend(names);
        l.reserved.extend(words_kept(t));
        if bad { unread = unread.or(sentences(t).into_iter().find(|s| { let s = low(s); s.contains("reserved font name") || any_word(&s, &["rfn"]) }).map(|s| (*p, short(&s)))); }
    }
    let own: Texts = texts.iter().filter(|t| t.0 != "text" && t.0 != "name").collect();
    let beside: Texts = texts.iter().filter(|t| t.0 == "text" && !t.1.trim().is_empty()).collect();
    let mut copyright = texts.iter().filter(|t| t.0 == "copyright").map(|t| t.1.as_str()).collect::<Vec<_>>().join("\n");
    if texts.iter().any(|t| t.0 == "licence" && low(&t.1).contains("all rights reserved")) { copyright.push_str("\nAll rights reserved."); }
    let first = |list: &Texts, f: &dyn Fn(&str) -> Option<String>| list.iter().find_map(|(p, t)| f(t).map(|s| (*p, s)));
    let fits = |list: &Texts| KNOWN.iter().find_map(|n| first(list, &|t| if n.answer < Answer::NotClear { granted(t, n) } else { mentioned(t, n) }).map(|x| (n, x)));
    // A stricter licence for a part of the font, or for a part of what lies beside it.
    let stricter = |list: &Texts| KNOWN.iter().filter(|m| m.answer >= Answer::NotClear).find_map(|m| first(list, &|t| mentioned(t, m)).map(|x| (m, x)));
    let against = first(&own, &refusal);
    let mine = |t: &str| { let (head, sets) = sets(t); belongs(head, family, &copyright) || sets.iter().any(|s| s.chars.is_none() && belongs(s.text, family, &copyright)) };
    if let Some((n, (place, proof))) = fits(&own) {
        (l.name, l.answer, l.place, l.proof) = (n.name, n.answer, place, proof);
        if n.answer == Answer::Forbidden && any_word(&low(&l.proof), TURN) { l.answer = Answer::NotClear; }
        if l.answer < Answer::NotClear {
            if let Some((m, (p, s))) = stricter(&own) { (l.name, l.answer, l.place, l.proof) = (m.name, Answer::NotClear, p, s); }
        }
        if l.name != "Bitstream Vera" && l.answer < Answer::NotClear {
            if let Some((p, s)) = against.clone().or_else(|| first(&own, &soft_no)) { (l.answer, l.place, l.proof) = (Answer::NotClear, p, s); }
        }
        // The text beside it can be stricter than the font.
        if l.answer < Answer::NotClear {
            for (_, t) in &beside {
                match all_say(t) {
                    Some(x) if x.0 >= Answer::NotClear => { (l.answer, l.name, l.place, l.proof) = (Answer::NotClear, if x.1.is_empty() { l.name } else { x.1 }, "text", x.2); break; }
                    Some(x) if rank(x.1) < rank(l.name) && mine(t) => (l.name, l.answer) = (x.1, l.answer.max(x.0)),
                    None => if let Some(s) = doubt(t).or_else(|| refusal(t)) { (l.answer, l.place, l.proof) = (Answer::NotClear, "text", s); break; }
                    _ => {}
                }
            }
        }
    } else if let Some((answer, name, proof)) = beside.iter().find_map(|t| all_say(&t.1)) {
        (l.name, l.answer, l.place, l.proof) = (name, answer, "text", proof);
        if let Some((p, s)) = against.clone().or_else(|| first(&own, &soft_no)) {
            (l.answer, l.place, l.proof) = (Answer::NotClear, p, s);
        } else if l.answer < Answer::NotClear && !beside.iter().any(|t| mine(&t.1)) {
            let line = beside[0].1.lines().map(|x| x.trim()).find(|x| !x.is_empty() && !x.starts_with("//")).unwrap_or("");
            (l.answer, l.place, l.proof) = (Answer::NotClear, "other_text", short(line));
        }
    } else {
        for n in KNOWN {
            if let Some((place, proof)) = first(&own, &|t| mentioned(t, n)).or_else(|| first(&beside, &|t| mentioned(t, n))) { (l.name, l.place, l.proof) = (n.name, place, proof); break; }
        }
        if let Some((p, s)) = against.or_else(|| first(&beside, &refusal)) {
            (l.answer, l.name, l.place, l.proof) = (Answer::Forbidden, "", p, s);
        } else if l.name.is_empty() {
            if let Some((p, t)) = texts.iter().find(|t| t.0 != "name" && !t.1.trim().is_empty()) { (l.place, l.proof) = (p, short(t)); }
        }
    }
    if l.answer < Answer::NotClear {
        // One word of a sold font, or a reserved name that cannot be read: a person has to look.
        let words = plain_words(family);
        let limit = || own.iter().find_map(|(p, t)| match *p { "licence" => strange(t, &words), "address" => None, _ => limited(t) }.map(|s| (*p, s)));
        let sample = || core::iter::once(("name", family)).chain(texts.iter().filter(|t| t.0 == "name").map(|t| (t.0, t.1.as_str()))).find(|t| any_word(&low(&uncamel(t.1)), SAMPLE) || doubt(&uncamel(t.1)).is_some()).map(|t| (t.0, short(t.1)));
        if let Some((p, s)) = first(&own, &doubt).or_else(sample).or(unread).or_else(limit) { (l.answer, l.place, l.proof) = (Answer::NotClear, p, s); }
    }
    l.reserved.extend(match l.name { "Bitstream Vera" => &["Bitstream", "Vera"][..], "Ubuntu Font Licence" => &["Ubuntu"], _ => &[] }.iter().map(|w| w.to_string()));
    l.reserved.sort();
    l.reserved.dedup();
    if l.answer == Answer::Allowed && !l.reserved.is_empty() {
        l.answer = Answer::NewName;
    }
    // "Restricted" in the field for embedding means: no change and no exchange without a special permission.
    if embedding & 0xF == 2 {
        if l.name.is_empty() {
            (l.answer, l.place, l.proof) = (Answer::Forbidden, "embedding", "OS/2 fsType = 2 (Restricted License embedding)".into());
        } else if l.answer < Answer::NotClear {
            l.answer = Answer::NotClear;
            l.place = "embedding";
            l.proof = format!("OS/2 fsType = 2 (Restricted License embedding) — {}", l.proof);
        }
    }
    l
}
/// `beside`: the text of a licence file that lay beside the font, or "".
pub fn of(f: &Font, beside: &str) -> Licence {
    let places = [("licence", 13), ("copyright", 0), ("address", 14), ("trademark", 7), ("description", 10), ("name", 1), ("name", 16), ("name", 4), ("name", 5), ("name", 6)];
    let mut texts: Vec<(&'static str, String)> = places.iter().flat_map(|(p, i)| f.names(*i).into_iter().map(move |t| (*p, t))).collect();
    texts.extend([("copyright", f.notice()), ("text", beside.to_string())]);
    read(&texts, f.table(b"OS/2").u16(8), &f.family())
}
/// Two licences that both want the whole result for themselves cannot be mixed.
pub fn conflict(all: &[&Licence]) -> Option<(&'static str, &'static str)> {
    let has = |n: &str| all.iter().find(|l| l.name == n).map(|l| l.name);
    let own = ["OFL", "Ubuntu Font Licence", "GPL", "IPA", "CC BY-SA"];
    let found: Vec<&'static str> = own.iter().filter_map(|n| has(n)).collect();
    (found.len() > 1).then(|| (found[0], found[1]))
}
/// The licence of the result: the strictest one of the parts.
pub fn result(all: &[&Licence]) -> &'static str {
    ["GPL", "IPA", "CC BY-SA", "Ubuntu Font Licence", "OFL", "GUST", "Bitstream Vera", "Apache 2.0", "CC BY", "MIT", "BSD", "M+", "CC0", "Unlicense", "public domain", "WTFPL"].iter().find(|n| all.iter().any(|l| l.name == **n)).copied().unwrap_or("")
}
/// The full text of the Open Font License, without the line of the owner.
pub const OFL: &str = include_str!("ofl.txt");
