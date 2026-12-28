//! Erle's checker for a web page: the same dictionary, rules and model, called from a worker.
//!
//! A page and this share one memory. The page asks for room with `room`, writes there, and calls.
//! What comes back is a place in that memory: four bytes that say how long it is, and then text.

use erle_core::check::{Checker, Found, Kind};
use erle_core::names::Table;
use erle_tidy::typing::{Fix, Slip, Typing};
use std::cell::RefCell;

mod apostrophe;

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
    ///
    /// A word that lacks its apostrophe can make the word beside it look wrong: "hows it going" was read as "how is
    /// going". So the text is also read with the apostrophe put back, and where that clears up what is beside it, the
    /// apostrophe was all that was missing. Else it is only one of the things that are offered.
    pub fn check(&mut self, text: &str, model: bool) -> Vec<Found> {
        let mut found = self.look(text, model);
        let bare = apostrophe::missing(text, &self.names);
        if bare.is_empty() {
            return found;
        }
        let mut whole = String::with_capacity(text.len() + bare.len());
        let mut done = 0;
        for word in &bare {
            whole.push_str(&text[done..word.at]);
            whole.push('\'');
            done = word.at;
        }
        whole.push_str(&text[done..]);
        let again = self.look(&whole, model);

        // What is found is counted in letters.
        let letters = |byte: usize| text[..byte].chars().count();
        for (n, word) in bare.iter().enumerate() {
            let (start, end, to) = (letters(word.start), letters(word.end), word.whole(text));
            let on = |f: &Found| f.start < end && f.end > start;
            if found.iter().any(|f| on(f) && f.sure && f.offers.iter().any(|o| o.contains('\''))) {
                continue;
            }
            // Sure to be wrong, right beside it. The apostrophes that were put back moved everything after them.
            let beside = |f: &Found, start: usize, end: usize| f.sure && (f.end + 1 == start || f.start == end + 1);
            let clears = found.iter().any(|f| beside(f, start, end)) && !again.iter().any(|f| beside(f, start + n, end + n + 1));
            if clears {
                found.retain(|f| !on(f) && !beside(f, start, end));
                found.push(Found { start, end, kind: Kind::Marks, why: "Apostrophe".into(), offers: vec![to], sure: true });
            } else if let Some(f) = found.iter_mut().find(|f| f.start == start && f.end == end) {
                // What is sure stays first.
                f.offers.retain(|o| *o != to);
                f.offers.insert(usize::from(f.sure).min(f.offers.len()), to);
            } else if !found.iter().any(on) {
                found.push(Found { start, end, kind: Kind::Marks, why: "Apostrophe".into(), offers: vec![to], sure: false });
            }
        }
        found.sort_by_key(|f| f.start);
        found
    }

    fn look(&mut self, text: &str, model: bool) -> Vec<Found> {
        let mut found = self.checker.check(text, &self.names);
        // The page remembers what it was told, so nothing of the text is kept here.
        self.checker.forget();
        if let Some(fixes) = self.typing.as_ref().filter(|_| model).and_then(|t| t.fixes(text).ok()) {
            let fixes = fixes.into_iter().filter(|f| !matches!(f.slip, Slip::Ask) || asks(text, f.start));
            found = self.checker.with_typing(text, found, fixes.map(as_found).collect(), &self.names);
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
/// The words a question begins with. A title or a line of a list has no full stop either, and the
/// model takes those for questions too.
const ASKING: &[&str] = &[
    "who", "whom", "whose", "what", "which", "where", "when", "why", "how", "is", "are", "am", "was", "were", "do", "does",
    "did", "can", "could", "will", "would", "shall", "should", "may", "might", "must", "have", "has", "had", "isn't",
    "aren't", "wasn't", "weren't", "don't", "doesn't", "didn't", "can't", "couldn't", "won't", "wouldn't", "shouldn't",
    "haven't", "hasn't",
];

/// Whether the sentence that holds this place begins as a question does.
fn asks(text: &str, place: usize) -> bool {
    let before: String = text.chars().take(place).collect();
    let sentence = before.rsplit(['.', '!', '?', '\n']).next().unwrap_or("");
    let first = sentence.split_whitespace().find(|word| word.chars().any(char::is_alphabetic)).unwrap_or("");
    let first = first.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase().replace('’', "'");
    ASKING.contains(&first.as_str())
}

fn as_found(fix: Fix) -> Found {
    let (kind, why) = match fix.slip {
        Slip::Spelling => (Kind::Spelling, "Spelling"),
        Slip::Alike => (Kind::Grammar, "Sounds the same"),
        Slip::Other => (Kind::Grammar, "Another word"),
        Slip::Space => (Kind::Marks, "Two words"),
        Slip::Mark => (Kind::Marks, "Apostrophe"),
        Slip::Comma => (Kind::Marks, "Comma"),
        Slip::NoComma => (Kind::Marks, "No comma"),
        Slip::Ask => (Kind::Marks, "Question mark"),
        Slip::Stop => (Kind::Marks, "The sentence ends"),
        Slip::One => (Kind::Marks, "One word"),
        Slip::Missing => (Kind::Grammar, "A word is missing"),
        Slip::Extra => (Kind::Grammar, "A word too many"),
    };
    Found { start: fix.start, end: fix.end, kind, why: why.into(), offers: vec![fix.to], sure: fix.slip.sure() }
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
// Outside a browser, "open" is a name of the system's own.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Without the model: what is offered for each word that lacks its apostrophe, and where it is.
    fn told(text: &str) -> Vec<(String, String)> {
        let found = Engine::default().check(text, false);
        found.into_iter().map(|f| (text.chars().skip(f.start).take(f.end - f.start).collect(), f.offers.first().cloned().unwrap_or_default())).collect()
    }

    #[test]
    fn a_missing_apostrophe_is_offered_first() {
        assert_eq!(told("OK, hows it going with you?"), [("hows".into(), "how's".into())]);
        assert_eq!(told("🫐 Wheres teh dog?"), [("Wheres", "Where's"), ("teh", "the")].map(|(a, b)| (a.into(), b.into())));
    }

    #[test]
    fn only_a_question_gets_a_question_mark() {
        assert!(asks("My dog\n\nWhere is the dog", 22));
        assert!(asks("It rained. Can’t you come", 23));
        assert!(!asks("My dog", 3));
        assert!(!asks("We bought:\n- milk", 13));
        assert!(!asks("Is it? A day at the beach", 20));
    }

    #[test]
    fn some_are_not_missing() {
        let mut names = Table::default();
        assert!(apostrophe::missing("See thats.no today. I met Bob Whats there. WHATS", &names).is_empty());
        assert_eq!(apostrophe::missing("A hows is good.", &names).len(), 1);
        names = Table::parse("names\nhows = hows\n");
        assert!(apostrophe::missing("A hows is good.", &names).is_empty());
    }
}
