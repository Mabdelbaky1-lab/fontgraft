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
    /// Where the words stand: "licence", "copyright", "trademark", "address", "text" (given beside the font), "embedding" or "".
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
/// The first one that fits counts. A strict licence fits when it is only mentioned. A free one fits only when the text really grants it, see `grants`.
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
    k("CC0", Answer::Allowed, &["cc0", "creativecommons.org/publicdomain/zero/"], &["creativecommons.org/publicdomain/zero/1.0"], &["cc0 1.0 universal", "affirmer"]),
    k("public domain", Answer::Allowed, &["public domain"], &[], &[]),
    k("CC BY", Answer::Allowed, &["creativecommons.org/licenses/by/", "cc by 4.0", "cc-by-4.0", "cc by 3.0", "creative commons attribution 4.0"], &["creativecommons.org/licenses/by/4.0", "creativecommons.org/licenses/by/3.0"], &[]),
    k("MIT", Answer::Allowed, &["mit license", "mit licence"], &["opensource.org/licenses/mit", "opensource.org/license/mit", "mit-license.org"], &["permission is hereby granted, free of charge, to any person obtaining a copy of this software"]),
    k("BSD", Answer::Allowed, &["bsd license", "bsd licence", "bsd-3-clause", "bsd-2-clause"], &["opensource.org/licenses/bsd-3-clause", "opensource.org/licenses/bsd-2-clause"], &["redistribution and use in source and binary forms, with or without modification, are permitted"]),
    k("WTFPL", Answer::Allowed, &["wtfpl"], &["wtfpl.net", "wtfpl.net/about"], &[]),
    k("M+", Answer::Allowed, &[], &[], &["unlimited permission is granted to use, copy, and distribute"]),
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
const SOLD: &[&str] = &["eula", "end user license", "end user licence", "end-user license", "end-user licence", "trial", "evaluation", "personal use", "non-commercial", "noncommercial", "commercial font", "commercial license", "commercial licence", "commercial version", "must be bought", "must be purchased", "other rights reserved", "license request", "license requests", "desktop license", "desktop licence", "one user", "per user"];
/// "Is licensed under ...": only such words before the name of a licence grant something.
const GIVES: &[&str] = &["licensed under", "licenced under", "released under", "distributed under", "available under", "published under", "provided under", "is under", "are under", "license:", "licence:", "licensed with"];
const GIVES_AWAY: &[&str] = &["is in", "are in", "released into", "released to", "dedicated to", "placed in", "placed into", "given to"];
const NOT_THE_FONT: &[&str] = &["program", "programs", "tool", "tools", "editor", "hinting", "script", "scripts", "other", "others", "another", "some", "part", "parts", "portions", "icons", "documentation", "website"];

/// Small letters, without changing the length of the text.
fn low(s: &str) -> String {
    s.chars().map(|c| c.to_ascii_lowercase()).collect()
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
        for w in line.split_whitespace() {
            if !now.is_empty() { now.push(' '); }
            now.push_str(w);
            if w.ends_with(['.', '!', '?', ';']) { out.push(core::mem::take(&mut now)); }
        }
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
/// Does this sentence (small letters) give the font under this licence? A name alone, or "This font is licensed under NAME", nothing else.
fn grants(s: &str, l: &Known) -> bool {
    if any_word(s, TURN) { return false; }
    let short_names: &[&str] = if l.name == "MIT" { &["mit"] } else { &[] };
    l.words.iter().chain(short_names).any(|w| {
        let Some(i) = word_at(s, w) else { return false };
        let mut before = s[..i].trim_end();
        loop {
            let old = before;
            before = before.trim_end_matches([' ', '"', '\'', '(', '\u{201C}', '\u{2018}']).trim_end_matches("https://").trim_end_matches("http://").trim_end_matches("www.");
            for f in ["the", "sil", "a", "an", "gnu", "terms of", "conditions of", "terms and", "permissive", "free", "open source"] {
                if let Some(x) = before.strip_suffix(f) { if !x.chars().last().is_some_and(part_of_word) { before = x; } }
            }
            if before == old { break; }
        }
        if before.is_empty() {
            // The name alone: after it only a version, an address or the word "licence".
            let rest: Vec<&str> = s[i + w.len()..].split_whitespace().map(|x| x.trim_matches(|c: char| !c.is_alphanumeric())).filter(|x| !x.is_empty()).collect();
            return rest.len() <= 8 && rest.iter().all(|x| x.starts_with(|c: char| c.is_ascii_digit()) || x.contains('/') || ["version", "v1", "v2", "ofl", "mit", "license", "licence", "or", "later", "only"].contains(x) || x.starts_with("v1.") || x.starts_with("v2."));
        }
        let verbs = if l.name == "public domain" { GIVES_AWAY } else { GIVES };
        verbs.iter().any(|v| before.strip_suffix(v).is_some_and(|subject| {
            let subject = subject.trim();
            !any_word(subject, NOT_THE_FONT) && (subject.is_empty() || any_word(subject, &["font", "fonts", "typeface", "typefaces", "family", "this", "it", "they", "copyright"]))
        }))
    })
}
/// Is this a whole licence text, or a sentence that gives the font under this licence, or its own address? Returns the words that prove it.
fn granted(t: &str, l: &Known) -> Option<String> {
    let s = sentences(t);
    if let Some(x) = s.iter().find(|x| grants(&low(x), l)) { return Some(short(x)); }
    if !t.trim().contains(char::is_whitespace) && l.links.contains(&link(t).as_str()) { return Some(short(t)); }
    let all = low(&one_line(t));
    if !l.full.is_empty() && l.full.iter().all(|f| all.contains(f)) {
        return Some(s.iter().find(|x| low(x).contains(&l.full[0][..l.full[0].len().min(40)])).map_or_else(|| short(l.full[0]), |x| short(x)));
    }
    None
}
fn mentioned(t: &str, l: &Known) -> Option<String> {
    sentences(t).into_iter().find(|x| any_word(&low(x), l.words)).map(|x| short(&x))
}
/// The first sentence that forbids changes. Sentences of the known licences themselves do not count.
fn refusal(t: &str) -> Option<String> {
    sentences(t).into_iter().find(|x| {
        let s = low(x);
        let hit = NEVER.iter().any(|w| s.contains(w)) || any_word(&s, &["forbidden", "prohibited", "not permitted", "not allowed"]) && ["modif", "alter", "chang", "adapt", "derivative"].iter().any(|w| s.contains(w));
        hit && !s.contains("except in compliance with the license") && !from_ofl(&s)
    }).map(|x| short(&x))
}
/// The first sentence that sounds like a font that is sold or lent.
fn doubt(t: &str) -> Option<String> {
    sentences(t).into_iter().find(|x| { let s = low(x); (any_word(&s, SOLD) || s.contains("rights reserved") && any_word(&s, &["not", "unlike", "except", "only"])) && !from_ofl(&s) }).map(|x| short(&x))
}
fn from_ofl(s: &str) -> bool {
    s.len() > 30 && low(&one_line(OFL)).contains(s)
}

/// The lines of a licence file that name an owner.
pub fn copyrights(s: &str) -> Vec<String> {
    s.lines().map(|l| l.trim()).filter(|l| {
        let c = low(l);
        let named = c.strip_prefix("copyright ").is_some_and(|r| !["holder", "notice", "and ", "owner", "statement", "license", "law", "<", "[", "(c) <", "or "].iter().any(|w| r.starts_with(w)));
        (named || ["(c) ", "© ", "digitized data copyright"].iter().any(|w| c.starts_with(w))) && l.len() < 400
    }).map(|l| l.to_string()).take(12).collect()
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
/// The owners in lines of copyright, each as a list of telling words.
fn owners(s: &str) -> Vec<Vec<String>> {
    let s = low(&one_line(s)).replace('©', "copyright ").replace("(c)", " ");
    s.split("copyright").map(|x| { let end = ["with reserved", "with rfn", "all rights", ". ", " is a trademark"].iter().filter_map(|w| x.find(w)).min().unwrap_or(x.len()); telling(&x[..end]) }).filter(|v| !v.is_empty()).collect()
}
/// Does a licence text belong to this font? Its owner or its name must stand in the text.
pub fn belongs(text: &str, family: &str, copyright: &str) -> bool {
    let within = |a: &[String], b: &[String]| !a.is_empty() && a.iter().all(|x| b.contains(x));
    let lines = copyrights(text).join("\n");
    let (theirs, ours, name) = (lines.lines().flat_map(owners).collect::<Vec<_>>(), owners(copyright), telling(family));
    let kept = reserved(text);
    let bare = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect::<String>();
    theirs.iter().any(|t| within(&name, t) || ours.iter().any(|o| within(o, t) || within(t, o))) || kept.iter().any(|k| bare(k).chars().count() > 2 && bare(family).starts_with(&bare(k)))
}

/// The names that a licence keeps for itself: with Reserved Font Name "Example Mono".
pub fn reserved(s: &str) -> Vec<String> {
    names_kept(s).0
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
/// Reads the texts of a licence. Each comes with the name of its place; "text" is a file that lay beside the font.
/// "Allowed" needs two things: the licence is really given (`granted`), and nothing in the font speaks against it.
pub fn read(texts: &[(&'static str, String)], embedding: u16, family: &str) -> Licence {
    let mut l = Licence { answer: Answer::NotClear, name: "", proof: String::new(), place: "", reserved: Vec::new(), embedding };
    let mut unread = None;
    for (p, t) in texts {
        let (names, bad) = names_kept(t);
        l.reserved.extend(names);
        if bad { unread = unread.or(sentences(t).into_iter().find(|s| { let s = low(s); s.contains("reserved font name") || any_word(&s, &["rfn"]) }).map(|s| (*p, short(&s)))); }
    }
    l.reserved.sort();
    l.reserved.dedup();
    let own: Vec<&(&'static str, String)> = texts.iter().filter(|t| t.0 != "text").collect();
    let beside: Vec<&(&'static str, String)> = texts.iter().filter(|t| t.0 == "text" && !t.1.trim().is_empty()).collect();
    let copyright = texts.iter().find(|t| t.0 == "copyright").map_or("", |t| &t.1);
    let first = |list: &[&(&'static str, String)], f: &dyn Fn(&str) -> Option<String>| list.iter().find_map(|(p, t)| f(t).map(|s| (*p, s)));
    let fits = |list: &[&(&'static str, String)]| KNOWN.iter().find_map(|n| first(list, &|t| if n.answer < Answer::NotClear { granted(t, n) } else { mentioned(t, n) }).map(|x| (n, x)));
    let against = first(&own, &refusal);
    if let Some((n, (place, proof))) = fits(&own) {
        (l.name, l.answer, l.place, l.proof) = (n.name, n.answer, place, proof);
        if n.answer == Answer::Forbidden && any_word(&low(&l.proof), TURN) { l.answer = Answer::NotClear; }
        if l.name != "Bitstream Vera" && l.answer < Answer::NotClear {
            if let Some((p, s)) = &against { (l.answer, l.place, l.proof) = (Answer::NotClear, p, s.clone()); }
        }
    } else if let Some((n, (place, proof))) = fits(&beside) {
        (l.name, l.answer, l.place, l.proof) = (n.name, n.answer, place, proof);
        // A list of parts can name a stricter licence than the one of its first page.
        if let Some(m) = KNOWN.iter().find(|m| first(&beside, &|t| mentioned(t, m)).is_some()) { (l.name, l.answer) = (m.name, l.answer.max(m.answer)); }
        if let Some((p, s)) = &against {
            (l.answer, l.place, l.proof) = (Answer::NotClear, p, s.clone());
        } else if l.answer < Answer::NotClear && !beside.iter().any(|t| belongs(&t.1, family, copyright)) {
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
            if let Some((p, t)) = texts.iter().find(|t| !t.1.trim().is_empty()) { (l.place, l.proof) = (p, sentences(t).first().map_or(String::new(), |s| short(s))); }
        }
    }
    if l.answer < Answer::NotClear {
        // One word of a sold font, or a reserved name that cannot be read: a person has to look.
        if let Some((p, s)) = first(&own, &doubt).or_else(|| first(&beside, &doubt)).or_else(|| first(&beside, &refusal)).or(unread) { (l.answer, l.place, l.proof) = (Answer::NotClear, p, s); }
    }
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
    let texts: Vec<(&'static str, String)> = [("licence", 13), ("copyright", 0), ("address", 14), ("trademark", 7), ("description", 10)].iter().map(|(p, i)| (*p, f.name(*i).unwrap_or_default())).chain([("text", beside.to_string())]).collect();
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
    ["GPL", "IPA", "CC BY-SA", "Ubuntu Font Licence", "OFL", "GUST", "Bitstream Vera", "Apache 2.0", "CC BY", "MIT", "BSD", "M+", "CC0", "public domain", "WTFPL"].iter().find(|n| all.iter().any(|l| l.name == **n)).copied().unwrap_or("")
}
/// The full text of the Open Font License, without the line of the owner.
pub const OFL: &str = include_str!("ofl.txt");
