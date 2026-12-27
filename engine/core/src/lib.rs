//! Fontgraft's engine: reads fonts, takes letters, icons, joined signs and Arabic from them, and writes one new family.
//! It has no dependencies and no unsafe code, and it is built without the standard library: it has no way to open a file or a connection.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
extern crate alloc;

pub mod api;
pub mod arabic;
pub mod cff;
pub mod draw;
pub mod font;
pub mod joined;
pub mod json;
pub mod kept;
pub mod layout;
pub mod licence;
pub mod mix;
pub mod icons;
pub mod num;
pub mod outline;
pub mod place;
pub mod read;
pub mod shape;
pub mod var;
pub mod write;
pub mod zip;
