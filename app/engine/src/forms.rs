//! Why another form of the word: "After did", "It already happened", "More than one".
//!
//! Only what is certain is said. A reason that is wrong teaches something wrong, so where a form can be two things and
//! the word before it does not settle which, there is none.

use harper_core::DictWordMetadata;
use harper_core::spell::{Dictionary, FstDictionary};
use harper_core::{IrregularNouns, IrregularVerbs};

const HAVE: &[&str] = &["have", "has", "had", "having", "haven't", "hasn't", "hadn't", "i've", "you've", "we've", "they've"];
const BE: &[&str] = &["am", "is", "are", "was", "were", "be", "been", "isn't", "aren't", "wasn't", "weren't", "i'm", "you're", "we're", "they're"];
const PLAIN: &[&str] = &[
    "to", "do", "does", "did", "don't", "doesn't", "didn't", "can", "can't", "could", "couldn't", "will", "won't", "would",
    "wouldn't", "should", "shouldn't", "must", "might", "may", "i'll", "you'll", "he'll", "she'll", "we'll", "they'll", "let's",
];
const WHO: &[&str] = &["i", "you", "he", "she", "it", "we", "they", "who"];
const MANY: &[&str] = &["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "many", "several", "few", "these", "those", "both"];
const SINGLE: &[&str] = &["a", "an", "one", "this", "every", "each", "another"];

/// Why `was` is to be `to`, where it is another form of the same word. `before` is the text up to it.
pub fn reason(before: &str, was: &str, to: &str) -> Option<String> {
    let (was, to) = (was.to_lowercase(), to.to_lowercase());
    let word = FstDictionary::curated().get_word_metadata_str(&to)?.into_owned();
    if was == to || !related(&was, &to) {
        return None;
    }
    // Only a word that stands right before it counts: not one at the other side of a comma.
    let last = before.strip_suffix(' ').and_then(|b| b.rsplit(char::is_whitespace).next()).unwrap_or_default().replace('’', "'").to_lowercase();
    let after = |words: &[&str]| words.contains(&&last[..]);
    let past = word.is_verb_past_form() || word.is_verb_simple_past_form();
    let done = word.is_verb_past_form() || word.is_verb_past_participle_form();
    let ing = word.is_verb_progressive_form();
    let fits = after(HAVE) && done || after(BE) && (done || ing) || after(PLAIN) && word.is_verb_lemma();
    if fits {
        return Some(format!("After “{}”", last.replace('\'', "’")));
    }
    if after(MANY) && many(&word, &to) {
        return Some("More than one".into());
    }
    if after(SINGLE) && word.is_singular_noun() && !many(&word, &to) {
        return Some("Only one".into());
    }
    (after(WHO) && past && !ing).then(|| "It already happened".into())
}

fn many(word: &DictWordMetadata, to: &str) -> bool {
    word.is_non_singular_noun() || IrregularNouns::curated().get_singular_for_plural(to).is_some()
}

/// Two forms of one word: they come from the same one.
fn related(a: &str, b: &str) -> bool {
    let (a, b) = (roots(a), roots(b));
    a.iter().any(|root| b.contains(root))
}

fn roots(word: &str) -> Vec<String> {
    let mut roots = vec![word.to_string()];
    roots.extend(IrregularVerbs::curated().get_lemma_for_preterite(word).map(str::to_string));
    roots.extend(lemma_of_participle(word));
    roots.extend(IrregularNouns::curated().get_singular_for_plural(word).map(str::to_string));
    let words = FstDictionary::curated();
    let from = words.get_word_metadata_str(word).map(|m| m.derived_from.clone()).unwrap_or_default();
    roots.extend(from.iter().filter_map(|id| words.get_word_from_id(id)).map(|w| w.iter().collect()));
    roots
}

fn lemma_of_participle(word: &str) -> Option<String> {
    ["n", "en", "ne", "ten", "den", "ken", "e", ""].iter().find_map(|end| {
        let stem = word.strip_suffix(end)?;
        let verbs = IrregularVerbs::curated();
        [stem.to_string(), format!("{stem}e")].into_iter().find(|lemma| verbs.get_past_participle_for_lemma(lemma) == Some(word))
    })
}

#[cfg(test)]
mod tests {
    use super::reason;

    #[test]
    fn says_why_when_it_is_certain() {
        for (before, was, to, why) in [
            ("She didn't ", "went", "go", "After “didn’t”"),
            ("I have ", "went", "gone", "After “have”"),
            ("He has ", "ate", "eaten", "After “has”"),
            ("They are ", "play", "playing", "After “are”"),
            ("I want to ", "played", "play", "After “to”"),
            ("Yesterday she ", "walk", "walked", "It already happened"),
            ("Then we ", "go", "went", "It already happened"),
            ("We have two ", "dog", "dogs", "More than one"),
            ("I saw three ", "man", "men", "More than one"),
            ("This is a ", "apples", "apple", "Only one"),
        ] {
            assert_eq!(reason(before, was, to).as_deref(), Some(why), "{before}{was} > {to}");
        }
    }

    #[test]
    fn keeps_quiet_when_it_is_not() {
        for (before, was, to) in [
            ("I saw the ", "stairs", "stars"),
            ("The food ", "cook", "cooked"),
            ("I like the ", "walk", "walks"),
            ("I went to ", "there", "their"),
            ("a ", "broke", "broken"),
            ("I have, ", "went", "gone"),
        ] {
            assert_eq!(reason(before, was, to), None, "{before}{was} > {to}");
        }
    }
}
