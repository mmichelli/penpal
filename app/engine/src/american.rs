//! American spelling: "color", "center", "traveled". Nobody who writes it has misspelt anything. It is only asked about
//! where British spelling stands beside it, for then one of the two is not what the writer is used to.

use erle_core::check::{Found, Kind};
use harper_core::Dialect;
use harper_core::spell::{Dictionary, FstDictionary};

/// Whether the word is spelt this way in `one` of the two, and not in the `other`.
fn only(word: &str, one: Dialect, other: Dialect) -> bool {
    let word = FstDictionary::curated().get_word_metadata_str(&word.to_lowercase()).map(|m| m.dialects);
    word.is_some_and(|d| d.is_dialect_enabled_strict(one) && !d.is_dialect_enabled_strict(other))
}

pub fn leave(text: &str, found: &mut Vec<Found>) {
    let british = |text: &str| text.split(|c: char| !c.is_alphabetic()).any(|word| only(word, Dialect::British, Dialect::American));
    let american = |f: &Found| {
        let word: String = text.chars().skip(f.start).take(f.end - f.start).collect();
        f.kind == Kind::Spelling && !f.sure && only(&word, Dialect::American, Dialect::British)
    };
    // Looked for only when there is something to leave alone: this runs while somebody is writing.
    if found.iter().any(american) && !british(text) {
        found.retain(|f| !american(f));
    }
}
