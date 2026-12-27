//! The engine for a browser worker. Bytes and one text (JSON) go in, one text and some files come out.
//! The module imports nothing: there is no function that it could call to send anything anywhere.
#![cfg_attr(feature = "bare", no_std)]
extern crate alloc;

#[cfg(feature = "bare")]
mod bare;
#[cfg(not(feature = "bare"))]
mod watched;

use alloc::{string::String, vec::Vec};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};
use fontgraft_core::api::Session;

/// Did the browser refuse more memory? Then the page can say so, instead of "something went wrong".
static FULL: AtomicBool = AtomicBool::new(false);

/// What stays in memory between two calls. A worker is one thread, so nobody else can look at it.
struct Room(UnsafeCell<Option<(Session, Vec<u8>, String)>>);
unsafe impl Sync for Room {}
static ROOM: Room = Room(UnsafeCell::new(None));
#[allow(clippy::mut_from_ref)]
fn here() -> &'static mut (Session, Vec<u8>, String) {
    // SAFETY: one thread, and no exported function calls another one that keeps this borrowed.
    unsafe { &mut *ROOM.0.get() }.get_or_insert_with(Default::default)
}

/// Room for `bytes` bytes. The page writes a font or a question there.
#[no_mangle]
pub extern "C" fn room(bytes: u32) -> *mut u8 {
    let h = here();
    h.1 = alloc::vec![0; bytes as usize];
    h.1.as_mut_ptr()
}
/// What stands in the room is a font: the next question `open` reads it.
#[no_mangle]
pub extern "C" fn font_is_in() {
    let h = here();
    h.0.input = core::mem::take(&mut h.1);
}
/// What stands in the room is a question. Gives back how many files came out.
#[no_mangle]
pub extern "C" fn ask() -> u32 {
    let h = here();
    let q = core::mem::take(&mut h.1);
    h.2 = h.0.ask(core::str::from_utf8(&q).unwrap_or(""));
    h.0.files.len() as u32
}
/// Where the answer stands: UTF-8, `answer_bytes` long.
#[no_mangle]
pub extern "C" fn answer() -> *const u8 {
    here().2.as_ptr()
}
#[no_mangle]
pub extern "C" fn answer_bytes() -> u32 {
    here().2.len() as u32
}
/// Where a file stands, `file_bytes` long. They stay until the next question.
#[no_mangle]
pub extern "C" fn file(i: u32) -> *const u8 {
    here().0.files.get(i as usize).map_or(core::ptr::null(), |f| f.1.as_ptr())
}
#[no_mangle]
pub extern "C" fn file_bytes(i: u32) -> u32 {
    here().0.files.get(i as usize).map_or(0, |f| f.1.len() as u32)
}
/// After a stop in the middle: 1 when the browser had no more memory to give.
#[no_mangle]
pub extern "C" fn memory_is_full() -> u32 {
    FULL.load(Ordering::Relaxed) as u32
}
