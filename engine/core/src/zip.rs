//! A plain .zip file without compression: it never leaves this computer, so its size does not matter much.
use alloc::{string::String, vec::Vec};

pub fn crc(d: &[u8]) -> u32 {
    let mut t = [0u32; 256];
    for (i, e) in t.iter_mut().enumerate() {
        *e = (0..8).fold(i as u32, |c, _| if c & 1 != 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 });
    }
    !d.iter().fold(!0u32, |c, b| c >> 8 ^ t[((c ^ *b as u32) & 255) as usize])
}
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut o, mut list) = (Vec::with_capacity(files.iter().map(|f| f.1.len() + 200).sum()), Vec::new());
    for (name, d) in files {
        let at = o.len() as u32;
        let mut h = Vec::new();
        // Version 2.0, names in UTF-8, stored, 1 January 1980 (so that the same mix gives the same file)
        for v in [20u16, 0x800, 0, 0, 0x21] { h.extend(v.to_le_bytes()); }
        for v in [crc(d), d.len() as u32, d.len() as u32] { h.extend(v.to_le_bytes()); }
        for v in [name.len() as u16, 0] { h.extend(v.to_le_bytes()); }
        o.extend(b"PK\x03\x04");
        o.extend(&h);
        o.extend(name.as_bytes());
        o.extend(d);
        list.extend(b"PK\x01\x02\x14\x00");
        list.extend(&h);
        list.extend([0; 10]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (at, n) = (o.len() as u32, files.len() as u16);
    o.extend(&list);
    o.extend(b"PK\x05\x06\0\0\0\0");
    o.extend(n.to_le_bytes());
    o.extend(n.to_le_bytes());
    o.extend((list.len() as u32).to_le_bytes());
    o.extend(at.to_le_bytes());
    o.extend([0, 0]);
    o
}
