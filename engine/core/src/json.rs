//! Reading and writing JSON, as far as the page and the engine need it.
use alloc::{format, string::String, vec::Vec};

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
static NULL: Json = Json::Null;
impl Json {
    pub fn read(s: &str) -> Option<Json> {
        let mut r = Read { b: s.as_bytes(), s, p: 0 };
        let v = r.value(0)?;
        r.space();
        (r.p == r.b.len()).then_some(v)
    }
    pub fn get(&self, k: &str) -> &Json {
        match self {
            Json::Map(m) => m.iter().find(|x| x.0 == k).map_or(&NULL, |x| &x.1),
            _ => &NULL,
        }
    }
    pub fn str(&self) -> Option<&str> {
        if let Json::Str(s) = self { Some(s) } else { None }
    }
    pub fn num(&self) -> Option<f32> {
        if let Json::Num(n) = self { Some(*n as f32).filter(|n| n.is_finite()) } else { None }
    }
    pub fn uint(&self) -> Option<usize> {
        if let Json::Num(n) = self { (*n >= 0.0 && *n < 4e9).then_some(*n as usize) } else { None }
    }
    pub fn yes(&self) -> bool {
        *self == Json::Bool(true)
    }
    pub fn list(&self) -> &[Json] {
        if let Json::List(v) = self { v } else { &[] }
    }
    pub fn write(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => format!("{b}"),
            Json::Num(n) => format!("{n}"),
            Json::Str(s) => q(s),
            Json::List(v) => list(v.iter().map(|x| x.write())),
            Json::Map(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("{}:{}", q(k), v.write())).collect::<Vec<_>>().join(",")),
        }
    }
    pub fn is_null(&self) -> bool {
        *self == Json::Null
    }
}
struct Read<'a> {
    b: &'a [u8],
    s: &'a str,
    p: usize,
}
impl Read<'_> {
    fn space(&mut self) {
        while matches!(self.b.get(self.p), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.p += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.space();
        let ok = self.b.get(self.p) == Some(&c);
        self.p += ok as usize;
        ok
    }
    fn value(&mut self, deep: u8) -> Option<Json> {
        if deep > 20 {
            return None;
        }
        self.space();
        match *self.b.get(self.p)? {
            b'{' => {
                self.p += 1;
                let mut m = Vec::new();
                if self.eat(b'}') { return Some(Json::Map(m)); }
                loop {
                    self.space();
                    let k = self.text()?;
                    if !self.eat(b':') { return None; }
                    m.push((k, self.value(deep + 1)?));
                    if self.eat(b'}') { return Some(Json::Map(m)); }
                    if !self.eat(b',') { return None; }
                }
            }
            b'[' => {
                self.p += 1;
                let mut v = Vec::new();
                if self.eat(b']') { return Some(Json::List(v)); }
                loop {
                    v.push(self.value(deep + 1)?);
                    if self.eat(b']') { return Some(Json::List(v)); }
                    if !self.eat(b',') { return None; }
                }
            }
            b'"' => self.text().map(Json::Str),
            _ => {
                for (w, v) in [("null", Json::Null), ("true", Json::Bool(true)), ("false", Json::Bool(false))] {
                    if self.b[self.p..].starts_with(w.as_bytes()) {
                        self.p += w.len();
                        return Some(v);
                    }
                }
                let a = self.p;
                while matches!(self.b.get(self.p), Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) {
                    self.p += 1;
                }
                self.s.get(a..self.p)?.parse().ok().map(Json::Num)
            }
        }
    }
    fn text(&mut self) -> Option<String> {
        if self.b.get(self.p) != Some(&b'"') {
            return None;
        }
        self.p += 1;
        let mut o = String::new();
        loop {
            let a = self.p;
            while !matches!(self.b.get(self.p)?, b'"' | b'\\') {
                self.p += 1;
            }
            o.push_str(self.s.get(a..self.p)?);
            self.p += 1;
            if self.b[self.p - 1] == b'"' {
                return Some(o);
            }
            let c = *self.b.get(self.p)?;
            self.p += 1;
            o.push(match c {
                b'n' => '\n', b't' => '\t', b'r' => '\r', b'b' => '\u{8}', b'f' => '\u{c}', b'"' | b'\\' | b'/' => c as char,
                b'u' => {
                    let hex = |r: &mut Self| { let v = u32::from_str_radix(r.s.get(r.p..r.p + 4)?, 16).ok()?; r.p += 4; Some(v) };
                    let a = hex(self)?;
                    let v = if (0xD800..0xDC00).contains(&a) && self.b[self.p..].starts_with(b"\\u") {
                        self.p += 2;
                        let b = hex(self)?;
                        0x10000 + ((a - 0xD800) << 10) + (b.wrapping_sub(0xDC00) & 0x3FF)
                    } else { a };
                    char::from_u32(v).unwrap_or('\u{FFFD}')
                }
                _ => return None,
            });
        }
    }
}
/// A text with its quotation marks.
pub fn q(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\u{0}'..='\u{1f}' | '\u{2028}' | '\u{2029}' => o.push_str(&format!("\\u{:04x}", c as u32)),
            _ => o.push(c),
        }
    }
    o.push('"');
    o
}
pub fn list(v: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", v.into_iter().collect::<Vec<_>>().join(","))
}
