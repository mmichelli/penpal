//! Erle's checker for a web page: the same dictionary, rules and model, called from a worker.
//!
//! A page and this share one memory. The page asks for room with `room`, writes there, and calls.
//! What comes back is a place in that memory: four bytes that say how long it is, and then text.

use erle_core::check::{Checker, Found, Kind};
use erle_core::names::Table;
use erle_tidy::typing::{Fix, Slip, Typing};
use std::cell::RefCell;

/// Between the parts of one finding, between its offers, and between findings.
const PART: char = '\u{1f}';
const OFFER: char = '\u{1d}';
const ONE: char = '\u{1e}';

#[derive(Default)]
pub struct Engine {
    checker: Checker,
    names: Table,
    typing: Option<Typing>,
}

impl Engine {
    pub fn open(&mut self, layers: &[u8], table: Vec<u8>, words: &[u8]) -> Result<(), String> {
        self.typing = Some(Typing::of(layers, table, words)?);
        Ok(())
    }

    pub fn names(&mut self, sheet: &str) {
        self.names = Table::parse(sheet);
    }

    /// One part of a text. Without `model` only the dictionary and the rules answer, which is quick.
    pub fn check(&mut self, text: &str, model: bool) -> Vec<Found> {
        let mut found = self.checker.check(text, &self.names);
        // The page remembers what it was told, so nothing of the text is kept here.
        self.checker.forget();
        if let Some(fixes) = self.typing.as_ref().filter(|_| model).and_then(|t| t.fixes(text).ok()) {
            found = self.checker.with_typing(text, found, fixes.into_iter().map(as_found).collect(), &self.names);
        }
        found.iter_mut().filter(|f| f.kind == Kind::Spelling).for_each(|f| f.why = "Spelling".into());
        found
    }

    /// The same as text, with places counted as a browser counts them.
    pub fn told(&mut self, text: &str, model: bool) -> String {
        let mut places = vec![0];
        places.extend(text.chars().scan(0, |at, c| {
            *at += c.len_utf16();
            Some(*at)
        }));
        let one = |f: Found| {
            let kind = match f.kind {
                Kind::Spelling => "spelling",
                Kind::Grammar => "grammar",
                Kind::Marks => "marks",
                Kind::Yours => "yours",
            };
            let offers = f.offers.join(&OFFER.to_string());
            let sure = if f.sure { "sure" } else { "ask" };
            [&places[f.start].to_string(), &places[f.end].to_string(), kind, sure, &f.why, &offers].map(|s| s.to_string()).join(&PART.to_string())
        };
        self.check(text, model).into_iter().map(one).collect::<Vec<_>>().join(&ONE.to_string())
    }
}

/// As the Erle on a phone and on a laptop says it (`crates/phone`, `crates/service`).
fn as_found(fix: Fix) -> Found {
    let (kind, why) = match fix.slip {
        Slip::Spelling => (Kind::Spelling, "Spelling"),
        Slip::Alike => (Kind::Grammar, "Sounds the same"),
        Slip::Other => (Kind::Grammar, "Another word"),
        Slip::Space => (Kind::Marks, "Two words"),
        Slip::Mark => (Kind::Marks, "Apostrophe"),
        Slip::Comma => (Kind::Marks, "Comma"),
    };
    Found { start: fix.start, end: fix.end, kind, why: why.into(), offers: vec![fix.to], sure: true }
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::default();
}

/// Room for `long` bytes. Whoever is given it hands it back with the call it is for.
#[no_mangle]
pub extern "C" fn room(long: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; long].into_boxed_slice()).cast()
}

/// # Safety
/// `at` came from `room(long)` and is not used again.
unsafe fn taken(at: *mut u8, long: usize) -> Vec<u8> {
    Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, long)).into_vec()
}

fn given(text: String) -> *mut u8 {
    let long = (text.len() as u32).to_le_bytes();
    Box::into_raw([&long[..], text.as_bytes()].concat().into_boxed_slice()).cast()
}

/// # Safety
/// `at` came from `check` or `open`, and `long` is what its first four bytes said.
#[no_mangle]
pub unsafe extern "C" fn done(at: *mut u8, long: usize) {
    drop(taken(at, long + 4));
}

/// Gives back what went wrong, or nothing.
///
/// # Safety
/// Each place came from `room`, with that length.
#[no_mangle]
pub unsafe extern "C" fn open(layers: *mut u8, a: usize, table: *mut u8, b: usize, words: *mut u8, c: usize) -> *mut u8 {
    let (layers, table, words) = (taken(layers, a), taken(table, b), taken(words, c));
    given(ENGINE.with_borrow_mut(|e| e.open(&layers, table, &words)).err().unwrap_or_default())
}

/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn names(at: *mut u8, long: usize) {
    let sheet = taken(at, long);
    ENGINE.with_borrow_mut(|e| e.names(&String::from_utf8_lossy(&sheet)));
}

/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn check(at: *mut u8, long: usize, model: bool) -> *mut u8 {
    let text = taken(at, long);
    given(ENGINE.with_borrow_mut(|e| e.told(&String::from_utf8_lossy(&text), model)))
}

/// The rules load a small tagger, and before its numbers are read in it fills itself with any numbers at all.
/// Nothing that is answered depends on them, so here they are always the same.
#[cfg(target_arch = "wasm32")]
#[no_mangle]
unsafe extern "Rust" fn __getrandom_v03_custom(to: *mut u8, long: usize) -> Result<(), getrandom::Error> {
    to.write_bytes(7, long);
    Ok(())
}
