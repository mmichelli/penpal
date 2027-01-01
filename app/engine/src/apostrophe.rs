//! Words that are nothing at all without their apostrophe.

use crate::brands::one_letter_away;
use erle_core::check::Found;
use erle_core::names::Table;

/// Each with where the apostrophe goes. Words that also mean something without one ("its", "were", "lets"), and words that
/// are mixed up with another one ("youre", "whos", "hes", and "dont" for "done"), are not here: for those the whole sentence has to be read.
const BARE: [(&str, usize); 43] = [
    ("hows", 3), ("whats", 4), ("wheres", 5), ("whens", 4), ("thats", 4), ("theres", 5), ("heres", 4), ("shes", 3),
    ("youve", 3), ("youll", 3), ("theyve", 4), ("theyll", 4), ("weve", 2), ("itll", 2),
    ("thatll", 4), ("couldve", 5), ("shouldve", 6), ("wouldve", 5), ("mustve", 4),
    ("didnt", 4), ("doesnt", 5), ("isnt", 3), ("arent", 4), ("wasnt", 4), ("werent", 5), ("hasnt", 4),
    ("havent", 5), ("hadnt", 4), ("couldnt", 6), ("wouldnt", 6), ("shouldnt", 7), ("mustnt", 5), ("neednt", 5),
    ("mightnt", 6), ("maynt", 4), ("oughtnt", 6), ("darent", 5), ("shant", 4),
    ("youd", 3), ("theyd", 4), ("whatll", 4), ("whod", 3), ("howd", 3),
];

/// A word that lacks its apostrophe: where it is, and where the apostrophe goes, in bytes.
pub struct Bare {
    pub start: usize,
    pub end: usize,
    pub at: usize,
}

impl Bare {
    pub fn whole(&self, text: &str) -> String {
        format!("{}'{}", &text[self.start..self.at], &text[self.at..self.end])
    }
}

pub fn missing(text: &str, names: &Table) -> Vec<Bare> {
    let part = |c: char| c.is_alphanumeric() || matches!(c, '\'' | '’' | '-' | '_' | '@' | '/' | '#');
    let mut out = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let rest = &text[start..];
        let long = rest.find(|c| !part(c)).unwrap_or(rest.len());
        if long == 0 {
            start += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let (word, end) = (&rest[..long], start + long);
        // "im.no" is an address.
        let address = text[end..].strip_prefix('.').is_some_and(|t| t.starts_with(char::is_alphanumeric)) || text[..start].ends_with('.');
        if let Some((_, at)) = BARE.iter().find(|(bare, _)| word.eq_ignore_ascii_case(bare)) {
            if !address && !names.spells(word) && written_as_usual(text, start, word) {
                out.push(Bare { start, end, at: start + at });
            }
        }
        start = end;
    }
    out
}

/// Small letters, or a capital where a sentence begins. Anything else may be a name.
fn written_as_usual(text: &str, start: usize, word: &str) -> bool {
    let first = word.starts_with(|c: char| c.is_ascii_uppercase());
    let rest_small = word[1..].bytes().all(|b| b.is_ascii_lowercase());
    let before = text[..start].trim_end_matches([' ', '"', '“', '‘', '(', '*', '_']);
    rest_small && (!first || !before.ends_with(char::is_alphanumeric))
}
/// What a word would be without its "n't", and with it.
const NOT: [(&str, &str); 22] = [
    ("must", "mustn't"), ("need", "needn't"), ("might", "mightn't"), ("may", "mayn't"), ("dare", "daren't"), ("ought", "oughtn't"), ("can", "can't"),
    ("could", "couldn't"), ("should", "shouldn't"), ("would", "wouldn't"), ("do", "don't"), ("does", "doesn't"), ("did", "didn't"), ("is", "isn't"),
    ("are", "aren't"), ("was", "wasn't"), ("were", "weren't"), ("has", "hasn't"), ("have", "haven't"), ("had", "hadn't"), ("shall", "shan't"),
    ("will", "won't"),
];

/// "You mustnt take these" is never made into "You must take these". What was written has its "nt", or all but a letter
/// of it, and what is offered has lost the "not": then the word with "n't" comes first.
pub fn keep_the_not(text: &str, found: &mut [Found]) {
    let letters: Vec<char> = text.chars().collect();
    for f in found.iter_mut() {
        let was: String = letters[f.start..f.end].iter().filter(|c| c.is_alphabetic()).flat_map(|c| c.to_lowercase()).collect();
        if was.len() < 4 || !was.ends_with('t') || !was.contains('n') {
            continue;
        }
        let Some(first) = f.offers.first() else { continue };
        let lost = first.split(' ').next().unwrap_or_default().to_lowercase();
        if first.contains("n't") || first.contains("n’t") || first.contains("not") || lost == was {
            continue;
        }
        let near = |whole: &str| {
            let bare = whole.replace('\'', "");
            was == bare || (was.len() > 4 && was.chars().next() == bare.chars().next() && one_letter_away(&was, &bare))
        };
        let Some((_, whole)) = NOT.iter().find(|(stem, whole)| *stem == lost && near(whole)) else { continue };
        let whole = if letters[f.start].is_uppercase() { whole[..1].to_uppercase() + &whole[1..] } else { whole.to_string() };
        f.offers.retain(|offer| *offer != whole);
        f.offers.insert(0, whole);
        f.offers.truncate(3);
        f.why = "Apostrophe".into();
    }
}

