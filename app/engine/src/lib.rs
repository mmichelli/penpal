//! Erle's checker for a web page: the same dictionary, rules and model, called from a worker.
//!
//! A page and this share one memory. The page asks for room with `room`, writes there, and calls.
//! What comes back is a place in that memory: four bytes that say how long it is, and then text.

use erle_core::check::{Checker, Found, Kind};
use erle_core::names::Table;
use erle_tidy::typing::{Fix, Slip, Typing};
use std::cell::RefCell;

mod american;
mod apostrophe;
mod brands;
mod forms;
mod short;
pub mod voice;

/// Between the parts of one finding, between its offers, and between findings.
const PART: char = '\u{1f}';
const OFFER: char = '\u{1d}';
const ONE: char = '\u{1e}';

/// Two of these run side by side in a page: one answers with the dictionary and the rules, the other reads with the
/// model, and never loads the dictionary.
#[derive(Default)]
pub struct Engine {
    checker: Option<Checker>,
    names: Table,
    typing: Option<Typing>,
}

impl Engine {
    /// The model keeps its weights small: 200 MB less memory, and nearly as fast. It reads `at_once` pieces of words.
    pub fn open(&mut self, layers: &[u8], table: Vec<u8>, words: &[u8], at_once: usize) -> Result<(), String> {
        let mut typing = Typing::of_size(layers, table, words, true)?;
        typing.remember(400, at_once);
        self.typing = Some(typing);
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
    ///
    /// `read` is what the model said of each of `texts(text)`.
    pub fn check(&mut self, text: &str, read: Option<Vec<Vec<Fix>>>) -> Vec<Found> {
        let mut read = read.unwrap_or_default().into_iter();
        let mut found = self.look(text, read.next());
        its_before_a_number(text, &mut found);
        let bare = apostrophe::missing(text, &self.names);
        if bare.is_empty() {
            apostrophe::keep_the_not(text, &mut found);
            found.sort_by_key(|f| f.start);
            return found;
        }
        let again = self.look(&whole(text, &bare), read.next());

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
        apostrophe::keep_the_not(text, &mut found);
        found.sort_by_key(|f| f.start);
        found
    }

    /// What the model has to read before `check` can say all of it: the text, and the same with its apostrophes.
    pub fn texts(&self, text: &str) -> Vec<String> {
        let bare = apostrophe::missing(text, &self.names);
        let again = (!bare.is_empty()).then(|| whole(text, &bare));
        std::iter::once(text.to_string()).chain(again).collect()
    }

    /// What the model says of one text.
    pub fn read(&self, text: &str) -> Vec<Fix> {
        self.typing.as_ref().and_then(|t| t.fixes(text).ok()).unwrap_or_default()
    }

    fn look(&mut self, text: &str, fixes: Option<Vec<Fix>>) -> Vec<Found> {
        let checker = self.checker.get_or_insert_with(Checker::for_writing);
        let mut found = checker.check(text, &self.names);
        // The page remembers what it was told, so nothing of the text is kept here.
        checker.forget();
        if let Some(fixes) = fixes {
            let fixes = fixes.into_iter().filter(|f| !matches!(f.slip, Slip::Ask) || asks(text, f.start)).map(|f| unasked(text, f));
            let (names, fixes): (Vec<Fix>, Vec<Fix>) = fixes.partition(|f| f.slip == Slip::Name);
            // The dictionary does not know everybody.
            found.retain(|f| f.kind != Kind::Spelling || names.iter().all(|n| n.end <= f.start || n.start >= f.end));
            let (mut doubts, typed): (Vec<Found>, Vec<Found>) = fixes.into_iter().map(as_found).map(|f| Found { sure: f.sure && !(f.why == MISSING && a_scrap(text, f.start)), ..f }).partition(|f| f.why == DOUBT);
            found = checker.with_typing(text, found, typed, &self.names);
            // A rule that asks about the same word has one more answer to the same question.
            for doubt in &mut doubts {
                let same = |f: &Found| (f.start, f.end) == (doubt.start, doubt.end) && f.kind == Kind::Grammar && !f.sure;
                if let Some(rule) = found.iter().position(same) {
                    let more = found.remove(rule).offers.into_iter().filter(|o| !doubt.offers.contains(o)).collect::<Vec<_>>();
                    doubt.offers.extend(more);
                    doubt.offers.truncate(3);
                }
            }
            // Whatever else was found there is surer.
            let doubts = checker.with_typing(text, Vec::new(), doubts, &self.names);
            let alone = |d: &Found| found.iter().all(|f| f.end <= d.start || f.start >= d.end);
            let alone: Vec<Found> = doubts.into_iter().filter(alone).collect();
            found.extend(alone);
            found.sort_by_key(|f| f.start);
        }
        found.iter_mut().filter(|f| beside_it(text, f)).for_each(|f| (f.kind, f.sure, f.why) = (Kind::Marks, true, "Apostrophe".into()));
        // The rules can also stumble over the letter that is left after it.
        let whole: Vec<(usize, usize)> = found.iter().filter(|f| beside_it(text, f)).map(|f| (f.start, f.end)).collect();
        found.retain(|f| whole.iter().all(|&(start, end)| (f.start, f.end) == (start, end) || f.end <= start || f.start >= end));
        found.iter_mut().filter(|f| f.kind == Kind::Spelling).for_each(|f| f.why = "Spelling".into());
        found.iter_mut().filter(|f| f.why == MATCH).for_each(|f| f.why = together(text, f).unwrap_or_else(|| f.why.clone()));
        found.iter_mut().for_each(|f| teach(text, f));
        short::put_right(text, &mut found, |word| self.names.spells(word));
        brands::put_right(text, &mut found, |word| self.names.spells(word));
        brands::offer_listed(text, &mut found);
        brands::keep_the_side(text, &mut found);
        brands::be_kind(text, &mut found);
        brands::ask_which(text, &mut found);
        american::leave(text, &mut found);
        // A cheque from the bank is one, whatever the model makes of it.
        found.retain(|f| !a_cheque(text, f));
        // Who works "lates" has written what they meant.
        found.iter_mut().filter(|f| written(text, f).eq_ignore_ascii_case("lates")).for_each(|f| f.sure = false);
        // Harper: "This word's canonical spelling is all-caps."
        found.iter_mut().filter(|f| f.why.contains("canonical spelling")).for_each(|f| f.why = "Capital letters".into());
        found
    }

    /// The sentence that holds this place, turned round so that it says who did it: where it is, who it says did it, and
    /// the new one, what to ask, the words that are passive, and who may have done it, the likeliest first. The new one is empty while nobody has said who. Nothing at all comes for a sentence that can't be turned round.
    pub fn turned(&self, text: &str, place: usize, who: &str) -> String {
        let letters = |units: usize| text.chars().scan(0, |at, c| { *at += c.len_utf16(); Some(*at) }).take_while(|at| *at <= units).count();
        let units = |letters: usize| text.chars().take(letters).map(char::len_utf16).sum::<usize>().to_string();
        let Some(passive) = voice::passive(text, letters(place)) else { return String::new() };
        let own = passive.who.clone().unwrap_or_default();
        let near = voice::likely(text, &passive);
        // Nobody was written: the likeliest is shown.
        let who = if !own.is_empty() { &own } else if who.trim().is_empty() { &near[0] } else { who.trim() };
        let new = if who.is_empty() { String::new() } else { passive.by(who) };
        let said = text.chars().skip(passive.said.0).take(passive.said.1 - passive.said.0).collect();
        let near = near.join(&ONE.to_string());
        [units(passive.start), units(passive.end), own, new, passive.asks(), said, near].join(&PART.to_string())
    }

    /// Every "was broken" whose sentence could say who did it: where that stands, and the sentence. One a line.
    pub fn passives(&self, text: &str) -> String {
        let units = |letters: usize| text.chars().take(letters).map(char::len_utf16).sum::<usize>().to_string();
        voice::passives(text).iter().map(|p| [p.said.0, p.said.1, p.start, p.end].map(units).join(" ")).collect::<Vec<_>>().join("\n")
    }

    /// The same as text, with places counted as a browser counts them.
    pub fn told(&mut self, text: &str, read: Option<Vec<Vec<Fix>>>) -> String {
        let mut places = vec![0];
        places.extend(text.chars().scan(0, |at, c| {
            *at += c.len_utf16();
            Some(*at)
        }));
        let one = |f: Found| {
            let kind = match f.kind {
                _ if f.why == DOUBT => "doubt",
                Kind::Spelling => "spelling",
                Kind::Grammar => "grammar",
                Kind::Marks => "marks",
                Kind::Yours => "yours",
            };
            let offers = f.offers.join(&OFFER.to_string());
            let sure = if f.sure { "sure" } else { "ask" };
            [&places[f.start].to_string(), &places[f.end].to_string(), kind, sure, &f.why, &offers].map(|s| s.to_string()).join(&PART.to_string())
        };
        self.check(text, read).into_iter().map(one).collect::<Vec<_>>().join(&ONE.to_string())
    }
}

/// As the Erle on a phone and on a laptop says it (`crates/phone`, `crates/service`).
/// "Like its 1999": before a number, "its" is nearly always "it's". It can be right ("its 1999 budget"),
/// so it is asked and not changed.
fn its_before_a_number(text: &str, found: &mut Vec<Found>) {
    let letters: Vec<char> = text.chars().collect();
    let word = |at: usize| at == 0 || !letters[at - 1].is_alphanumeric() && letters[at - 1] != '\'' && letters[at - 1] != '’';
    for start in 0..letters.len().saturating_sub(4) {
        let its = letters[start..start + 3].iter().collect::<String>();
        if !its.eq_ignore_ascii_case("its") || !word(start) || letters[start + 3] != ' ' || !letters[start + 4].is_ascii_digit() {
            continue;
        }
        if found.iter().any(|f| f.start < start + 3 && f.end > start) {
            continue;
        }
        let to = format!("{}'s", &its[..2]);
        found.push(Found { start, end: start + 3, kind: Kind::Marks, why: "Apostrophe".into(), offers: vec![to], sure: false });
    }
}

/// "That;s": the key beside the apostrophe. A semicolon never stands inside a word, so this is sure.
fn beside_it(text: &str, found: &Found) -> bool {
    let was: String = text.chars().skip(found.start).take(found.end - found.start).collect();
    was.contains(';') && found.offers.first().is_some_and(|to| to.replace('’', "'") == was.replace(';', "'"))
}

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

/// A last word that is spelt wrong can come back with a question mark too. Where nothing is asked, only the word is put
/// right, and the stop that was written stays.
fn unasked(text: &str, mut fix: Fix) -> Fix {
    let was: String = text.chars().skip(fix.start).take(fix.end - fix.start).collect();
    if !fix.to.ends_with('?') || was.ends_with('?') || asks(text, fix.start) {
        return fix;
    }
    fix.end -= usize::from(was.ends_with('.'));
    for word in std::iter::once(&mut fix.to).chain(&mut fix.or) {
        word.truncate(word.trim_end_matches('?').len());
    }
    fix
}

fn written(text: &str, found: &Found) -> String {
    text.chars().skip(found.start).take(found.end - found.start).collect()
}

/// "The cheque", "my cheque": a thing, and not what is done to homework.
fn a_cheque(text: &str, found: &Found) -> bool {
    const WHOSE: &[&str] = &["the", "a", "this", "that", "my", "your", "his", "her", "our", "their", "no", "every", "another"];
    let before: String = text.chars().take(found.start).collect();
    let before = before.split_whitespace().next_back().unwrap_or_default().to_lowercase();
    ["cheque", "cheques"].contains(&&written(text, found).to_lowercase()[..]) && WHOSE.contains(&&before[..])
}

/// Whether the line that holds this place is a few words with no stop: a title or a note, which needs no "it's" to be right.
fn a_scrap(text: &str, place: usize) -> bool {
    let before: String = text.chars().take(place).collect();
    let after: String = text.chars().skip(place).collect();
    let line = [before.rsplit('\n').next().unwrap_or_default(), after.split('\n').next().unwrap_or_default()].concat();
    line.split_whitespace().count() < 4 && !line.trim_end().ends_with(['.', '!', '?'])
}

/// The text with the apostrophes that it lacks.
fn whole(text: &str, bare: &[apostrophe::Bare]) -> String {
    let mut whole = String::with_capacity(text.len() + bare.len());
    let mut done = 0;
    for word in bare {
        whole.push_str(&text[done..word.at]);
        whole.push('\'');
        done = word.at;
    }
    whole.push_str(&text[done..]);
    whole
}

/// What the model said, as text for the other worker: a line for each thing to put right.
fn packed(fixes: &[Fix]) -> String {
    let slip = |fix: &Fix| SLIPS.iter().position(|s| *s == fix.slip).unwrap_or_default();
    fixes.iter().map(|f| format!("{}{PART}{}{PART}{}{PART}{}{PART}{}{ONE}", f.start, f.end, slip(f), f.to, f.or.join(&OFFER.to_string()))).collect()
}

fn unpacked(said: &str) -> Vec<Fix> {
    let one = |line: &str| {
        let mut part = line.splitn(5, PART);
        let mut number = || part.next()?.parse::<usize>().ok();
        let (start, end, slip) = (number()?, number()?, *SLIPS.get(number()?)?);
        let to = part.next()?.to_string();
        Some(Fix { start, end, slip, to, or: part.next()?.split(OFFER).filter(|or| !or.is_empty()).map(str::to_string).collect() })
    };
    said.split(ONE).filter_map(one).collect()
}

const SLIPS: [Slip; 16] = [
    Slip::Spelling, Slip::Alike, Slip::Other, Slip::Space, Slip::Mark, Slip::Comma, Slip::NoComma, Slip::Ask, Slip::Stop, Slip::One,
    Slip::Missing, Slip::Extra, Slip::Agree, Slip::Doubt, Slip::Guess, Slip::Name,
];

/// The word can be right.
const DOUBT: &str = "Are you sure?";
const MISSING: &str = "A word is missing";

/// The verb does not go with who does it.
const MATCH: &str = "Must match";

/// "They were": the two words that go together, shown where they stand beside each other. In "the boy with the shoes are"
/// it is not the word beside it, so only the small words that say who are shown.
fn together(text: &str, found: &Found) -> Option<String> {
    const WHO: [&str; 12] = ["i", "you", "he", "she", "it", "we", "they", "this", "that", "these", "those", "there"];
    let letters: Vec<char> = text.chars().collect();
    let who = |word: &str| WHO.contains(&&word.to_lowercase()[..]).then(|| word.to_string());
    let before: String = letters[..found.start].iter().collect();
    let after: String = letters[found.end..].iter().collect();
    let to = found.offers.first()?;
    if let Some(who) = before.strip_suffix(' ').and_then(|b| b.rsplit(|c: char| c.is_whitespace()).next()).and_then(who) {
        return Some(format!("{who} {to}"));
    }
    let next = after.strip_prefix(' ')?.split(|c: char| !c.is_alphanumeric()).next().and_then(who)?;
    Some(format!("{to} {next}"))
}

/// The model says that it is another word. If it is another form of the same one, the card can say why.
fn teach(text: &str, found: &mut Found) {
    if !["Another word", "Sounds alike", MATCH].contains(&&found.why[..]) {
        return;
    }
    let before: String = text.chars().take(found.start).collect();
    let was: String = text.chars().skip(found.start).take(found.end - found.start).collect();
    if let Some(why) = found.offers.first().and_then(|to| forms::reason(&before, &was, to)) {
        found.why = why;
    }
}

fn as_found(fix: Fix) -> Found {
    let (kind, why) = match fix.slip {
        Slip::Spelling | Slip::Guess => (Kind::Spelling, "Spelling"),
        Slip::Alike => (Kind::Grammar, "Sounds alike"),
        Slip::Other => (Kind::Grammar, "Another word"),
        Slip::Space => (Kind::Marks, "Two words"),
        Slip::Mark => (Kind::Marks, "Apostrophe"),
        Slip::Comma => (Kind::Marks, "Comma"),
        Slip::NoComma => (Kind::Marks, "No comma"),
        Slip::Ask => (Kind::Marks, "Question mark"),
        Slip::Stop => (Kind::Marks, "The sentence ends"),
        Slip::One => (Kind::Marks, "One word"),
        Slip::Missing => (Kind::Grammar, MISSING),
        Slip::Extra => (Kind::Grammar, "A word too many"),
        Slip::Agree => (Kind::Grammar, MATCH),
        Slip::Doubt => (Kind::Grammar, DOUBT),
        Slip::Name => (Kind::Spelling, "A name"),
    };
    let sure = fix.sure();
    Found { start: fix.start, end: fix.end, kind, why: why.into(), offers: std::iter::once(fix.to).chain(fix.or).collect(), sure }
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
pub unsafe extern "C" fn open(layers: *mut u8, a: usize, table: *mut u8, b: usize, words: *mut u8, c: usize, at_once: usize) -> *mut u8 {
    let (layers, table, words) = (taken(layers, a), taken(table, b), taken(words, c));
    given(ENGINE.with_borrow_mut(|e| e.open(&layers, table, &words, at_once)).err().unwrap_or_default())
}

/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn names(at: *mut u8, long: usize) {
    let sheet = taken(at, long);
    ENGINE.with_borrow_mut(|e| e.names(&String::from_utf8_lossy(&sheet)));
}

/// What the dictionary and the rules find.
///
/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn check(at: *mut u8, long: usize) -> *mut u8 {
    let text = taken(at, long);
    given(ENGINE.with_borrow_mut(|e| e.told(&String::from_utf8_lossy(&text), None)))
}

/// `Engine::turned`: the place, who did it and the text come on a line each.
///
/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn turned(at: *mut u8, long: usize) -> *mut u8 {
    let asked = taken(at, long);
    let asked = String::from_utf8_lossy(&asked);
    let mut part = asked.splitn(3, '\n');
    let place = part.next().and_then(|p| p.parse().ok()).unwrap_or_default();
    let (who, text) = (part.next().unwrap_or_default(), part.next().unwrap_or_default());
    given(ENGINE.with_borrow(|e| e.turned(text, place, who)))
}

/// Which sentences could say who did it.
///
/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn passives(at: *mut u8, long: usize) -> *mut u8 {
    let text = taken(at, long);
    given(ENGINE.with_borrow(|e| e.passives(&String::from_utf8_lossy(&text))))
}

/// What the model has to read for a text, a line each.
///
/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn texts(at: *mut u8, long: usize) -> *mut u8 {
    let text = taken(at, long);
    given(ENGINE.with_borrow(|e| e.texts(&String::from_utf8_lossy(&text)).join("\n")))
}

/// The model reads those lines, and gives a line back for each.
///
/// # Safety
/// `at` came from `room(long)`.
#[no_mangle]
pub unsafe extern "C" fn read_all(at: *mut u8, long: usize) -> *mut u8 {
    let texts = taken(at, long);
    let texts = String::from_utf8_lossy(&texts);
    given(ENGINE.with_borrow(|e| texts.split('\n').map(|t| packed(&e.read(t))).collect::<Vec<_>>().join("\n")))
}

/// Everything that is found: the text, and what `read_all` gave for it.
///
/// # Safety
/// Each place came from `room`, with that length.
#[no_mangle]
pub unsafe extern "C" fn check_all(at: *mut u8, long: usize, said: *mut u8, b: usize) -> *mut u8 {
    let (text, said) = (taken(at, long), taken(said, b));
    let read = String::from_utf8_lossy(&said).split('\n').map(unpacked).collect();
    given(ENGINE.with_borrow_mut(|e| e.told(&String::from_utf8_lossy(&text), Some(read))))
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
        let found = Engine::default().check(text, None);
        found.into_iter().map(|f| (text.chars().skip(f.start).take(f.end - f.start).collect(), f.offers.first().cloned().unwrap_or_default())).collect()
    }

    #[test]
    fn a_missing_apostrophe_is_offered_first() {
        assert_eq!(told("OK, hows it going with you?"), [("hows".into(), "how's".into())]);
        assert_eq!(told("🫐 Wheres teh dog?"), [("Wheres", "Where's"), ("teh", "the")].map(|(a, b)| (a.into(), b.into())));
    }

    #[test]
    fn not_is_never_lost() {
        let offered = |text: &str, was: &str, offers: &[&str]| {
            let start = text.find(was).unwrap();
            let offers = offers.iter().map(|o| o.to_string()).collect();
            let mut found = vec![Found { start, end: start + was.len(), kind: Kind::Spelling, why: String::new(), offers, sure: true }];
            apostrophe::keep_the_not(text, &mut found);
            found.remove(0).offers
        };
        for was in ["mustnt", "musnt", "mussnt", "musent", "mustent", "musint", "mus'nt"] {
            assert_eq!(offered(&format!("You {was} take these."), was, &["must"])[0], "mustn't", "{was}");
        }
        assert_eq!(offered("You neednt come.", "neednt", &["need to"])[0], "needn't");
        assert_eq!(offered("I ca nt come.", "ca nt", &["can"])[0], "can't");
        assert_eq!(offered("Mustnt grumble.", "Mustnt", &["Must"])[0], "Mustn't");
        assert_eq!(offered("I want it.", "want", &["was"]), ["was"]);
        assert_eq!(offered("The parent came.", "parent", &["are"]), ["are"]);
    }

    #[test]
    fn a_cheque_from_the_bank_stays_one() {
        let model = |text: &str, was: &str, to: &str, slip: Slip| {
            let start = text.rfind(was).unwrap();
            let says = vec![Fix { start, end: start + was.len(), to: to.into(), slip, or: Vec::new() }];
            Engine::default().check(text, Some(vec![says])).into_iter().filter(|f| f.start == start).map(|f| f.sure).collect::<Vec<_>>()
        };
        assert!(model("Could you check that the cheque has cleared?", "cheque", "check", Slip::Alike).is_empty());
        assert_eq!(model("Can you cheque my homework?", "cheque", "check", Slip::Alike), [true]);
        assert_eq!(model("They are on lates this week.", "lates", "late", Slip::Spelling), [false]);
    }

    #[test]
    fn a_reason_is_short() {
        let found = Engine::default().check("The tv is on.", None);
        assert!(found.iter().any(|f| f.offers == ["TV"] && f.why == "Capital letters"), "{found:?}");
    }

    #[test]
    fn its_before_a_number_is_asked_about() {
        let mut found = Vec::new();
        its_before_a_number("Party like its 1999. Its 5 now, and bits 4, and its budget.", &mut found);
        let at: Vec<(usize, String, bool)> = found.iter().map(|f| (f.start, f.offers[0].clone(), f.sure)).collect();
        assert_eq!(at, [(11, "it's".to_string(), false), (21, "It's".to_string(), false)]);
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
    fn what_the_model_says_survives_the_way_between_two_workers() {
        let fixes: Vec<Fix> = SLIPS.iter().enumerate().map(|(n, slip)| Fix { start: n, end: n + 2, to: format!("a {n}, b"), slip: *slip, or: vec!["c".into(); n % 3] }).collect();
        assert_eq!(unpacked(&packed(&fixes)), fixes);
        assert!(unpacked("").is_empty());
        let e = Engine::default();
        assert_eq!(e.texts("Its fine, hows it going"), ["Its fine, hows it going", "Its fine, how's it going"]);
        assert_eq!(e.texts("All is well."), ["All is well."]);
    }

    #[test]
    fn who_is_named_before_is_offered() {
        let engine = Engine::default();
        let offered = |text: &str| engine.turned(text, text.encode_utf16().count(), "").rsplit(PART).next().map(str::to_string);
        let by = |who: &str| engine.turned("The room is cleaned every day.", 5, who).split(PART).nth(3).map(str::to_string);
        assert_eq!(by("He").as_deref(), Some("He cleans the room every day."));
        assert_eq!(by("They").as_deref(), Some("They clean the room every day."));
        for (text, who) in [
            ("Anna ran. John fell. John was pushed.", "Anna"),
            ("We came home. The window was broken.", "We"),
            ("We saw John. The window was broken.", "John\u{1e}We"),
            // Most likely John is he.
            ("John fell. He was pushed.", "They"),
            ("They were robbed.", "We"),
            ("The window was broken.", "They"),
        ] {
            assert_eq!(offered(text).as_deref(), Some(who), "{text}");
        }
    }

    #[test]
    fn a_verb_is_shown_with_who_does_it() {
        let shown = |text: &str, was: &str, to: &str| {
            let start = text.find(was).map(|at| text[..at].chars().count()).unwrap();
            together(text, &as_found(Fix { start, end: start + was.len(), to: to.into(), slip: Slip::Agree, or: Vec::new() }))
        };
        assert_eq!(shown("🫐 They was late.", "was", "were").as_deref(), Some("They were"));
        assert_eq!(shown("Does they know?", "Does", "Do").as_deref(), Some("Do they"));
        assert_eq!(shown("The boy with the shoes are here.", "are", "is"), None);
        assert_eq!(shown("I saw them. They, was", "was", "were"), None);
    }

    #[test]
    fn to_and_too_are_told_apart_in_writing() {
        assert_eq!(told("He goes too the restroom."), [("too".to_string(), "to".to_string())]);
    }

    #[test]
    fn a_semicolon_in_a_word_is_an_apostrophe() {
        for (text, to) in [("I don;t know.", "don't"), ("It;s a nice day.", "It's")] {
            let found = Engine::default().check(text, None);
            assert_eq!(found.iter().map(|f| (&f.offers[0][..], f.sure)).collect::<Vec<_>>(), [(to, true)], "{text}");
        }
        assert!(Engine::default().check("He came; we left.", None).is_empty());
    }

    #[test]
    fn american_spelling_is_nobodys_mistake() {
        let marked = |text: &str| Engine::default().check(text, None).into_iter().map(|f| f.offers[0].clone()).collect::<Vec<_>>();
        for text in ["My favorite color is gray.", "He traveled to the harbor.", "Mom is at the theater.", "The Color of the sweater."] {
            assert!(marked(text).is_empty(), "{text} {:?}", marked(text));
        }
        assert_eq!(marked("My favourite color is blue."), ["colour"]);
        assert_eq!(marked("My favorite colr is blue.").len(), 1);
    }

    #[test]
    fn a_word_that_was_split_is_put_together() {
        for (text, was, to) in [
            ("We heard something from the bath room.", "bath room", "bathroom"),
            ("It is the biggest class room at school.", "class room", "classroom"),
            ("I have to do my home work.", "home work", "homework"),
        ] {
            assert_eq!(told(text), [(was.to_string(), to.to_string())], "{text}");
        }
        assert_eq!(told("I can see a red bird in a cage."), []);
    }

    #[test]
    fn a_sentence_is_turned_round_where_it_stands() {
        let told = |place, who| Engine::default().turned("🫐 It fell. The cup was broken.", place, who).replace(PART, "|");
        assert_eq!(told(20, "Tom"), "12|31||Tom broke the cup.|Who broke the cup?|was broken|They");
        assert_eq!(told(20, ""), "12|31||They broke the cup.|Who broke the cup?|was broken|They");
        assert_eq!(told(4, "Tom"), "");
    }

    #[test]
    fn some_are_not_missing() {
        let mut names = Table::default();
        assert!(apostrophe::missing("See thats.no today. I met Bob Whats there. WHATS", &names).is_empty());
        assert_eq!(apostrophe::missing("A hows is good.", &names).len(), 1);
        names = Table::parse("names\nhows = hows\n");
        assert!(apostrophe::missing("A hows is good.", &names).is_empty());
    }

    #[test]
    fn every_passive_is_found_where_it_stands() {
        let engine = Engine::default();
        assert_eq!(engine.passives("🫐 We came. The window was broken. I was tired. The cake was eaten by the dog."), "23 33 12 34\n57 66 48 78");
        assert_eq!(engine.passives("The window was broken."), "11 21 0 22");
        assert_eq!(engine.passives("The boys broke it."), "");
    }

    #[test]
    fn a_few_words_with_no_stop_need_no_more() {
        assert!(a_scrap("We ran.\nbad wether\nWe ran home now.", 8));
        assert!(!a_scrap("It bad.", 3));
        assert!(!a_scrap("We went to shop", 11));
    }

    /// The model saw a question in "low blood presure", and Fix all would have put the mark there.
    #[test]
    fn a_word_that_is_put_right_gets_no_question_mark() {
        let told = |text: &str, start: usize, end: usize| {
            let fix = unasked(text, Fix { start, end, to: "pressure?".into(), slip: Slip::Spelling, or: Vec::new() });
            (fix.end, fix.to)
        };
        assert_eq!(told("low blood presure", 10, 17), (17, "pressure".into()));
        assert_eq!(told("It is low blood presure.", 16, 24), (23, "pressure".into()));
        assert_eq!(told("Is it low blood presure", 16, 23), (23, "pressure?".into()));
    }
}
