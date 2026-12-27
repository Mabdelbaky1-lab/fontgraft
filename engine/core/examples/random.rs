// Thousands of random mixes, also with damaged fonts.   random KIND COUNT SEED OUT_DIR KEEP_EVERY FONT...      KIND: mixes | damaged
// No mix may stop the program, take long, or give a font that the engine itself cannot read again.
use fontgraft_core::{api::Session, font::Font, shape::Rules};
use std::{panic::catch_unwind, sync::Arc, time::Instant};
struct Dice(u64);
impl Dice {
    fn n(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as usize % n.max(1) }
    fn one<'a, T>(&mut self, v: &'a [T]) -> &'a T { let i = self.n(v.len()); &v[i] }
    fn yes(&mut self, of: usize) -> bool { self.n(of) == 0 }
}
fn harm(d: &mut Vec<u8>, r: &mut Dice) {
    let n = if d[0] == b't' { 0 } else { u16::from_be_bytes([d[4], d[5]]) as usize };
    let spots: Vec<(usize, usize)> = (0..n).map(|i| { let o = 12 + i * 16; (u32::from_be_bytes(d[o + 8..o + 12].try_into().unwrap()) as usize, u32::from_be_bytes(d[o + 12..o + 16].try_into().unwrap()) as usize) }).filter(|x| x.1 > 0 && x.0 + x.1 <= d.len()).collect();
    if spots.is_empty() { for _ in 0..4 { let i = r.n(d.len()); d[i] = r.n(256) as u8; } return; }
    match r.n(8) {
        0 => { let k = r.n(d.len()); d.truncate(k); }
        1 => { let i = r.n(12 + n * 16); d[i] = r.n(256) as u8; }
        2 => { let (a, l) = *r.one(&spots); let (b, m) = *r.one(&spots); let k = l.min(m).min(d.len() - a).min(d.len() - b); let part = d[b..b + k].to_vec(); d[a..a + k].copy_from_slice(&part); }
        _ => for _ in 0..1 + r.n(12) {
            // Mostly the first bytes of a table: there stand the counts and the distances.
            let (a, l) = *r.one(&spots);
            let i = a + if r.yes(3) { r.n(l) } else { r.n(l.min(80)) };
            if i + 1 < d.len() { match r.n(4) { 0 => d[i] ^= 1 << r.n(8), 1 => { d[i] = 0xFF; d[i + 1] = 0xFF; } 2 => { d[i] = 0; d[i + 1] = 0; } _ => d[i] = r.n(256) as u8 } }
        },
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (damaged, count, mut r, dir, keep) = (a[1] == "damaged", a[2].parse::<usize>().unwrap(), Dice(a[3].parse::<u64>().unwrap().wrapping_mul(0x9E3779B97F4A7C15) | 1), &a[4], a[5].parse::<usize>().unwrap());
    let fonts: Vec<Vec<u8>> = a[6..].iter().map(|f| std::fs::read(f).unwrap()).collect();
    // Most mixes start with a font that has all basic letters, or nearly everything would be refused at once.
    let full: Vec<Vec<u8>> = fonts.iter().filter(|d| Font::open(Arc::new((*d).clone()), 0).is_ok_and(|f| (0x21..0x7F).all(|c| f.glyph(c).is_some()))).cloned().collect();
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    let (mut made, mut refused, mut stopped, mut slowest, mut kept, mut wrong) = (0, 0, 0, 0f64, 0, 0);
    let mut why: std::collections::BTreeMap<String, usize> = Default::default();
    for k in 0..count {
        let mut s = Session::default();
        let mut open = 0;
        let mut files = vec![];
        for i in 0..2 + r.n(4) {
            let first = i == 0 && !r.yes(20);
            let mut d = r.one(if first { &full } else { &fonts }).clone();
            if damaged { harm(&mut d, &mut r); }
            files.push(d);
        }
        let t = Instant::now();
        let kinds = ["regular", "bold", "italic", "bolditalic"];
        let mut recipe = String::new();
        let run = catch_unwind(std::panic::AssertUnwindSafe(|| {
            for d in &files { s.input = d.clone(); if !s.ask("{\"do\":\"open\"}").starts_with("{\"error") { open += 1; } }
            if open == 0 { return None; }
            let f = |r: &mut Dice| 1 + r.n(open);
            let mut q = format!("\"name\":\"Random Mix {k}\",\"letters\":{{\"font\":[{}{}],\"force\":{},\"zero\":\"{}\",\"choices\":{}}}", if r.yes(10) { f(&mut r) } else { 1 }, if r.yes(2) { format!(",{}", f(&mut r)) } else { String::new() }, !r.yes(3), r.one(&["", "slash", "dot", "plain"]), r.one(&["[]", "[\"ss01\",\"zero\"]", "[\"cv01\",\"ss02\",\"ss03\"]"]));
            if r.yes(2) { q += &format!(",\"line\":{}", 0.8 + r.n(20) as f32 / 10.0); }
            if !r.yes(3) { q += &format!(",\"joined\":{{\"from\":{},\"signs\":{},\"without\":{}}}", r.one(&[f(&mut Dice(r.0)).to_string(), "\"none\"".into(), "\"letters\"".into(), "\"drawn\"".into()]), r.yes(2), r.one(&["[]", "[\"!=\"]", "[\"==\",\"=>\",\"->\"]"])); }
            if !r.yes(3) { q += &format!(",\"arabic\":{{\"font\":{},\"cells\":\"{}\",\"scale\":{},\"up\":{}}}", f(&mut r), r.one(&["one", "auto", "two"]), 0.5 + r.n(20) as f32 / 10.0, r.n(3) as f32 / 20.0); }
            let mut g = vec![];
            for _ in 0..r.n(3) { g.push(if r.yes(2) { format!("{{\"font\":{},\"icons\":\"{}\"}}", f(&mut r), r.one(&["mono", "normal"])) } else { format!("{{\"font\":{},\"chars\":\"{}\",\"fit\":\"{}\",\"cells\":{},\"together\":{},\"overlap\":{},\"wins\":{},\"across\":\"{}\",\"scale\":{}}}", f(&mut r), r.one(&["A1-24F", "2190-22FF", "E000-F8FF", "20-10FFFF"]), r.one(&["fit", "shrink", "fill", "letters", "keep"]), r.one(&["1", "2", "\"auto\""]), r.yes(2), r.n(5) as f32 / 50.0, r.yes(2), r.one(&["left", "right", "middle"]), 0.5 + r.n(20) as f32 / 10.0) }); }
            q += &format!(",\"groups\":[{}],\"draw\":{}", g.join(","), r.one(&["[]", "[\"prompt\",\"lines\",\"blocks\",\"braille\"]", "[\"lines\"]"]));
            recipe = q;
            let x = s.ask(&format!("{{\"do\":\"mix\",\"test\":{},\"style\":\"{}\",\"recipe\":{{{recipe}}}}}", r.yes(2), r.one(&kinds)));
            Some((x, s.files.pop()))
        }));
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if ms > slowest { slowest = ms; if ms > 400.0 { eprintln!("slow {ms:.0} ms: number {k}"); let _ = std::fs::write(format!("{dir}/slow-{k}.json"), &recipe); for (i, d) in files.iter().enumerate() { let _ = std::fs::write(format!("{dir}/slow-{k}-{i}.bin"), d); } } }
        match run {
            Err(_) => { stopped += 1; eprintln!("stopped at {k}: {recipe}"); for (i, d) in files.iter().enumerate() { let _ = std::fs::write(format!("{dir}/stop-{k}-{i}.bin"), d); } }
            Ok(None) => refused += 1,
            Ok(Some((x, None))) => { refused += 1; *why.entry(x.chars().take(60).collect()).or_default() += 1; if x.contains("own_result") { wrong += 1; eprintln!("own result damaged at {k}: {recipe}"); } }
            Ok(Some((_, Some((_, d))))) => {
                made += 1;
                let ok = Font::open(Arc::new(d.clone()), 0).ok().is_some_and(|f| Rules::read(&f).is_some() && (0..f.n).all(|g| f.outline(g).is_some()));
                if !ok { wrong += 1; eprintln!("cannot be read again: {k}: {recipe}"); let _ = std::fs::write(format!("{dir}/wrong-{k}.ttf"), &d); }
                if made % keep == 0 { kept += 1; std::fs::write(format!("{dir}/mix-{}-{k}.ttf", a[1]), &d).unwrap(); }
            }
        }
    }
    println!("{} {count}: {made} fonts made, {refused} refused with a reason, {stopped} stops, {wrong} not readable again, slowest {slowest:.0} ms, {kept} kept", a[1]);
    let mut w: Vec<_> = why.into_iter().collect();
    w.sort_by_key(|x| std::cmp::Reverse(x.1));
    w.iter().take(8).for_each(|x| println!("   {} x {}", x.1, x.0));
    if stopped + wrong > 0 { std::process::exit(1) }
}
