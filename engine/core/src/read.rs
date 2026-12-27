//! Reading bytes that may be damaged: outside of the data every number is 0, and nothing ever stops the program.
use alloc::string::{String, ToString};

pub type Tag = [u8; 4];

/// Why something cannot be done: a short code for the page, and a detail.
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub code: &'static str,
    pub what: String,
}
pub fn fault<T>(code: &'static str, what: impl ToString) -> Result<T, Fault> {
    Err(Fault { code, what: what.to_string() })
}

#[derive(Clone, Copy, Default)]
pub struct Data<'a>(pub &'a [u8]);

impl<'a> Data<'a> {
    fn get<const N: usize>(self, o: usize) -> [u8; N] {
        match o.checked_add(N).and_then(|e| self.0.get(o..e)) {
            Some(s) => {
                let mut a = [0; N];
                a.copy_from_slice(s);
                a
            }
            None => [0; N],
        }
    }
    pub fn len(self) -> usize {
        self.0.len()
    }
    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }
    pub fn has(self, o: usize, n: usize) -> bool {
        o.checked_add(n).is_some_and(|e| e <= self.0.len())
    }
    pub fn u8(self, o: usize) -> u8 {
        self.0.get(o).copied().unwrap_or(0)
    }
    pub fn u16(self, o: usize) -> u16 {
        u16::from_be_bytes(self.get(o))
    }
    pub fn i16(self, o: usize) -> i16 {
        i16::from_be_bytes(self.get(o))
    }
    pub fn u32(self, o: usize) -> u32 {
        u32::from_be_bytes(self.get(o))
    }
    pub fn tag(self, o: usize) -> Tag {
        self.get(o)
    }
    pub fn at(self, o: usize) -> Data<'a> {
        Data(self.0.get(o..).unwrap_or(&[]))
    }
    pub fn part(self, o: usize, n: usize) -> Data<'a> {
        Data(o.checked_add(n).and_then(|e| self.0.get(o..e)).unwrap_or(&[]))
    }
    /// 2.14 fixed point.
    pub fn f2(self, o: usize) -> f32 {
        self.i16(o) as f32 / 16384.0
    }
}

pub trait Put {
    fn p16(&mut self, v: u16);
    fn pi(&mut self, v: i16);
    fn p32(&mut self, v: u32);
}
impl Put for alloc::vec::Vec<u8> {
    fn p16(&mut self, v: u16) {
        self.extend(v.to_be_bytes());
    }
    fn pi(&mut self, v: i16) {
        self.extend(v.to_be_bytes());
    }
    fn p32(&mut self, v: u32) {
        self.extend(v.to_be_bytes());
    }
}
