//! The list of names that makers keep for themselves and write only on their own site: page/fonts/fonts.json, "reserved".
//! Its patterns are the small part of regular expressions that such a list needs: ^ at the start, \b, groups ( | ), and ? after a sign or a group. Capitals do not matter.
use alloc::{string::String, vec::Vec};

/// Is every sign of the pattern one that is understood here? A test asks this for each line of the list.
pub fn known(p: &str) -> bool {
    let c: Vec<char> = p.chars().collect();
    let mut open = 0;
    for (i, x) in c.iter().enumerate() {
        let before = i.checked_sub(1).map(|k| c[k]);
        match x {
            '^' => if i > 0 { return false },
            '\\' => if c.get(i + 1) != Some(&'b') { return false },
            '(' => open += 1,
            ')' => { open -= 1; if open < 0 { return false } }
            '?' => if before.is_none_or(|b| matches!(b, '^' | '(' | '|' | '?')) { return false },
            '|' => if open == 0 { return false },
            '.' | '*' | '+' | '[' | ']' | '{' | '}' | '$' => return false,
            _ => {}
        }
    }
    open == 0 && !c.is_empty()
}
/// Does the name of a family fit to the pattern?
pub fn fits(pattern: &str, family: &str) -> bool {
    if !known(pattern) { return false; }
    let low = |s: &str| s.chars().flat_map(|c| c.to_lowercase()).collect::<Vec<char>>();
    let (p, s) = (low(pattern), low(family));
    if p[0] == '^' { !ends(&p[1..], &s, 0).is_empty() } else { (0..=s.len()).any(|i| !ends(&p, &s, i).is_empty()) }
}
/// All places where the name can stand after this piece of the pattern.
fn ends(p: &[char], s: &[char], at: usize) -> Vec<usize> {
    let mut now = alloc::vec![at];
    let mut i = 0;
    while i < p.len() && !now.is_empty() {
        let mut next: Vec<usize> = Vec::new();
        let size = match p[i] {
            '\\' => {
                let word = |k: Option<&char>| k.is_some_and(|c| c.is_alphanumeric() || *c == '_');
                next.extend(now.iter().filter(|a| word(a.checked_sub(1).and_then(|k| s.get(k))) != word(s.get(**a))));
                2
            }
            '(' => {
                let (mut deep, mut from, mut k) = (0, i + 1, i);
                loop {
                    match p[k] {
                        '(' => deep += 1,
                        ')' => deep -= 1,
                        _ => {}
                    }
                    if deep == 0 || deep == 1 && p[k] == '|' {
                        now.iter().for_each(|a| next.extend(ends(&p[from..k], s, *a)));
                        from = k + 1;
                    }
                    if deep == 0 { break; }
                    k += 1;
                }
                k + 1 - i
            }
            c => { next.extend(now.iter().filter(|a| s.get(**a) == Some(&c)).map(|a| a + 1)); 1 }
        };
        i += size;
        if p.get(i) == Some(&'?') { next.extend(&now); i += 1; }
        next.sort();
        next.dedup();
        now = next;
    }
    now
}
/// The words out of the list for this family.
pub fn words<'a>(list: &'a [(String, Vec<String>)], family: &'a str) -> impl Iterator<Item = &'a String> {
    list.iter().filter(move |x| fits(&x.0, family)).flat_map(|x| &x.1)
}
