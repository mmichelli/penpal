//! Names of shops, brands and people: known as they are written in `names.txt`, and put right where only a capital, an
//! apostrophe or a hyphen is missing. An abbreviation in capitals is nobody's misspelling.

use erle_core::check::{Found, Kind};
use std::collections::HashMap;
use std::sync::OnceLock;

struct Name {
    written: &'static str,
    /// A word or another name as well: known, but never put in place of what stands there.
    also: bool,
}

/// The most words in one name.
const LONGEST: usize = 2;

/// By their letters and figures alone: "cocacola".
fn names() -> &'static HashMap<String, Name> {
    static NAMES: OnceLock<HashMap<String, Name>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let lines = include_str!("names.txt").lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#'));
        lines.map(|line| (line.trim_start_matches('?'), line.starts_with('?'))).map(|(written, also)| (bare(written), Name { written, also })).collect()
    })
}

fn bare(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// "NRK", "PS5", "M&S": two to five capitals and figures, in a text that is not all in capitals.
fn shortened(word: &str, shouted: bool) -> bool {
    let capitals = word.chars().filter(|c| c.is_uppercase()).count();
    !shouted && capitals > 1 && word.chars().count() <= 5 && word.chars().all(|c| c.is_uppercase() || c.is_ascii_digit() || c == '&')
}

/// "My ", "the ": what comes after it is a thing.
fn owned(before: &[char]) -> bool {
    let before: String = before.iter().flat_map(|c| c.to_lowercase()).collect();
    ["my ", "your ", "his ", "her ", "our ", "their ", "the ", "an ", "a ", "this ", "that ", "new ", "old "].contains(&before.as_str())
}

/// `yours` says whether somebody has said that a word is right as it is.
pub fn put_right(text: &str, found: &mut Vec<Found>, yours: impl Fn(&str) -> bool) {
    let letters: Vec<char> = text.chars().collect();
    let shouted = !letters.iter().any(|c| c.is_lowercase());
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut at = 0;
    for run in letters.split(|c| c.is_whitespace()) {
        if let (Some(first), Some(last)) = (run.iter().position(|c| c.is_alphanumeric()), run.iter().rposition(|c| c.is_alphanumeric())) {
            words.push((at + first, at + last + 1));
        }
        at += run.len() + 1;
    }
    let mut n = 0;
    while n < words.len() {
        let start = words[n].0;
        // The longest name that begins here, on one line and with nothing but a space inside it.
        let name = (1..=LONGEST.min(words.len() - n)).rev().find_map(|many| {
            let end = words[n + many - 1].1;
            let one = (1..many).all(|k| words[n + k].0 == words[n + k - 1].1 + 1 && letters[words[n + k].0 - 1] == ' ');
            let said: String = letters[start..end].iter().collect();
            // "I phone my mum" is no iPhone, and "my I phone" is.
            let one = one && !(said.starts_with("I ") && !n.checked_sub(1).is_some_and(|before| owned(&letters[words[before].0..start])));
            let whole = said.replace('’', "'");
            // "Lidl's" is Lidl.
            let short = whole.strip_suffix("'s").unwrap_or(&whole);
            let name = names().get(&bare(&whole)).map(|name| (name, whole.chars().count())).or_else(|| names().get(&bare(short)).map(|name| (name, short.chars().count())));
            name.filter(|_| one).map(|(name, long)| (name, start + long, whole.chars().take(long).collect::<String>(), many))
        });
        let on = |f: &Found, end: usize| f.start < end && f.end > start;
        match name {
            Some((name, end, said, many)) if said == name.written || (name.also && said == capital(name.written)) => {
                found.retain(|f| !on(f, end) || adds_a_sign(&letters, f));
                n += many;
            }
            Some((name, end, said, many)) if !name.also && !shouted && !yours(&said) => {
                found.retain(|f| !on(f, end));
                found.push(Found { start, end, kind: Kind::Marks, why: "It is a name".into(), offers: vec![name.written.into()], sure: false });
                n += many;
            }
            _ => {
                let end = words[n].1;
                if shortened(&letters[start..end].iter().collect::<String>(), shouted) {
                    found.retain(|f| !on(f, end) || f.kind != Kind::Spelling);
                }
                n += 1;
            }
        }
    }
    found.sort_by_key(|f| f.start);
}

/// Nobody should be offered one of these in place of their own name.
const HURTS: [&str; 32] = [
    "anal", "anus", "arse", "ass", "bastard", "bitch", "cretin", "cripple", "devil", "dung", "fag", "hitler", "hoax", "idiot", "maniac", "manure",
    "monkey", "moron", "nazi", "nazis", "pig", "racial", "racist", "rape", "rapist", "retard", "satan", "slave", "slut", "terrorist", "vermin", "whore",
];

/// Names for people that nobody is offered, whatever they wrote: "neuro" was offered the first of these.
const SLURS: [&str; 20] = [
    "negro", "negroes", "negroid", "nigger", "nigga", "niggaz", "faggot", "kike", "spic", "wetback", "coolie", "chink", "gook", "coon", "wog",
    "squaw", "poof", "poofter", "mongoloid", "spastic",
];

/// "Ngozi" is not offered "Nazi". What is one letter away may still be what was meant: "Nazzi Germany".
pub fn be_kind(text: &str, found: &mut Vec<Found>) {
    let letters: Vec<char> = text.chars().collect();
    found.retain_mut(|f| {
        let many = f.offers.len();
        f.offers.retain(|offer| {
            let offer = offer.to_lowercase();
            !SLURS.contains(&offer.as_str()) && !SLURS.contains(&offer.trim_end_matches('s').trim_end_matches(['\'', '’']))
        });
        if f.offers.is_empty() && many > 0 {
            return false;
        }
        if f.kind != Kind::Spelling || !letters[f.start].is_uppercase() {
            return true;
        }
        let was: String = letters[f.start..f.end].iter().collect::<String>().to_lowercase();
        f.offers.retain(|offer| {
            let offer = offer.to_lowercase().replace('’', "'");
            !HURTS.contains(&offer.strip_suffix("'s").unwrap_or(&offer)) || one_letter_away(&was, &offer)
        });
        !f.offers.is_empty()
    });
}

/// The shortest word that a listed one is offered for: shorter ones are too like each other.
const LONG_ENOUGH: usize = 6;

/// "prednisolon" is offered "prednisolone", and not only another medicine that the dictionary happens to know.
pub fn offer_listed(text: &str, found: &mut [Found]) {
    let letters: Vec<char> = text.chars().collect();
    for f in found.iter_mut().filter(|f| f.kind == Kind::Spelling && !f.sure && f.end - f.start >= LONG_ENOUGH) {
        let was: String = letters[f.start..f.end].iter().collect();
        let low = was.to_lowercase();
        let Some(near) = names().values().map(|name| name.written).filter(|name| one_letter_away(&low, &name.to_lowercase())).min() else { continue };
        let near = if letters[f.start].is_uppercase() { capital(near) } else { near.to_string() };
        // What the dictionary says is as near stays first.
        let place = f.offers.iter().take_while(|offer| one_letter_away(&low, &offer.to_lowercase())).count();
        f.offers.retain(|offer| *offer != near);
        f.offers.insert(place.min(f.offers.len()), near);
        f.offers.truncate(3);
    }
}

/// Two words where the wrong one does harm: "propane" and "propanol".
fn mixed() -> &'static Vec<(&'static str, &'static str)> {
    static MIXED: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    MIXED.get_or_init(|| include_str!("mixed.txt").lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split_once('/')).collect())
}

/// A slip that is as near to the one as to the other is a question, with both of them to choose from.
pub fn ask_which(text: &str, found: &mut [Found]) {
    let letters: Vec<char> = text.chars().collect();
    for f in found.iter_mut().filter(|f| f.kind == Kind::Spelling) {
        let Some(first) = f.offers.first().map(|offer| offer.to_lowercase()) else { continue };
        let was: Vec<char> = letters[f.start..f.end].iter().flat_map(|c| c.to_lowercase()).collect();
        let far = changes(&was, &first);
        let others = mixed().iter().filter_map(|(a, b)| if *a == first { Some(*b) } else if *b == first { Some(*a) } else { None });
        let Some(other) = others.filter(|other| changes(&was, other) <= far).min_by_key(|other| changes(&was, other)) else { continue };
        let other = if letters[f.start].is_uppercase() { capital(other) } else { other.to_string() };
        f.sure = false;
        f.offers.retain(|offer| *offer != other);
        f.offers.insert(1, other);
        f.offers.truncate(3);
    }
}

/// How many letters have to be put in, taken out or changed.
fn changes(a: &[char], b: &str) -> usize {
    let mut row: Vec<usize> = (0..=a.len()).collect();
    for (j, y) in b.chars().enumerate() {
        let mut before = row[0];
        row[0] = j + 1;
        for (i, x) in a.iter().enumerate() {
            let here = (before + usize::from(*x != y)).min(row[i] + 1).min(row[i + 1] + 1);
            before = row[i + 1];
            row[i + 1] = here;
        }
    }
    row[a.len()]
}

/// What follows "hypo" and "hyper" in words that mean the opposite of each other.
const OPPOSITES: [&str; 6] = ["tens", "glyc", "therm", "thyr", "vol", "vent"];

/// Low blood pressure is never made into high: "hypotenson" is "hypotension", whatever is nearer in the dictionary.
pub fn keep_the_side(text: &str, found: &mut Vec<Found>) {
    let letters: Vec<char> = text.chars().collect();
    found.retain_mut(|f| {
        let was: String = letters[f.start..f.end].iter().collect::<String>().to_lowercase();
        let (from, to) = match () {
            _ if was.starts_with("hypo") => ("yper", "ypo"),
            _ if was.starts_with("hyper") => ("ypo", "yper"),
            _ => return true,
        };
        let mut offers: Vec<String> = Vec::new();
        for offer in f.offers.drain(..) {
            let other = offer.get(1..).and_then(|rest| rest.strip_prefix(from)).filter(|rest| OPPOSITES.iter().any(|o| rest.starts_with(o)));
            let kept = other.map(|rest| format!("{}{to}{rest}", &offer[..1]));
            f.sure &= kept.is_none();
            let offer = kept.unwrap_or(offer);
            if !offers.contains(&offer) && offer.to_lowercase() != was {
                offers.push(offer);
            }
        }
        f.offers = offers;
        // "hypoventilation" was only thought to be the other one.
        !f.offers.is_empty()
    });
}

/// One letter more, less or other, or two that have changed places.
pub fn one_letter_away(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[same..], &b[same..]);
    let after = a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[..a.len() - after], &b[..b.len() - after]);
    (a.len() <= 1 && b.len() <= 1) || (a.len() == 2 && b.len() == 2 && a[0] == b[1] && a[1] == b[0])
}

/// "Ganache": as it is written where a sentence begins.
fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// Something is missing after the name, and the name itself stays.
fn adds_a_sign(letters: &[char], found: &Found) -> bool {
    let was: String = letters[found.start..found.end].iter().collect();
    found.offers.first().is_some_and(|to| to.len() > was.len() && to.starts_with(&was) && to[was.len()..].starts_with([',', '?', '.', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Engine;

    fn told(text: &str) -> Vec<(String, String)> {
        let found = Engine::default().check(text, None);
        found.into_iter().map(|f| (text.chars().skip(f.start).take(f.end - f.start).collect(), f.offers.first().cloned().unwrap_or_default())).collect()
    }

    #[test]
    fn i_phone_is_a_name_only_after_whose_it_is() {
        assert_eq!(told("I phone my mum every night."), []);
        assert_eq!(told("My I phone is broken."), [("I phone".to_string(), "iPhone".to_string())]);
    }

    #[test]
    fn a_name_is_right_as_it_is_written() {
        for text in [
            "I paid with Vipps.", "We shop at Rema 1000 and Aldi.", "Lidl's bread is good.", "I drank a Coca-Cola.", "Mohammed and Sigrid met Jakob.",
            "I watched NRK on my PS5.", "The M&S sandwich was good.", "She works at DNB.", "We ate at Wagamama.", "Maltesers are nice.", "We took the EMT course.", "The next bus is late.",
        ] {
            assert_eq!(told(text), [], "{text}");
        }
    }

    #[test]
    fn what_a_name_lacks_is_offered() {
        for (text, was, to) in [
            ("I paid with vipps.", "vipps", "Vipps"),
            ("I drank a coca cola.", "coca cola", "Coca-Cola"),
            ("I drank a cocacola.", "cocacola", "Coca-Cola"),
            ("We ate at mcdonalds yesterday.", "mcdonalds", "McDonald's"),
            ("We live in the uk now.", "uk", "UK"),
        ] {
            assert_eq!(told(text), [(was.to_string(), to.to_string())], "{text}");
        }
    }

    #[test]
    fn nobody_is_offered_an_insult_for_their_name() {
        let offered = |text: &str, end: usize, offers: &[&str]| {
            let offers = offers.iter().map(|o| o.to_string()).collect();
            let mut found = vec![Found { start: 0, end, kind: Kind::Spelling, why: String::new(), offers, sure: false }];
            be_kind(text, &mut found);
            found.into_iter().flat_map(|f| f.offers).collect::<Vec<_>>()
        };
        assert_eq!(offered("Ngozi is here", 5, &["Naomi", "Nazi"]), ["Naomi"]);
        assert_eq!(offered("Manpreet is here", 8, &["Manure's", "Manatee"]), ["Manatee"]);
        assert_eq!(offered("Nazzi Germany", 5, &["Nazi"]), ["Nazi"]);
        assert_eq!(offered("manyac", 6, &["maniac"]), ["maniac"]);
        assert_eq!(offered("neuro", 5, &["negro", "neuron", "Negros", "euro"]), ["neuron", "euro"]);
    }

    #[test]
    fn words_of_the_trades_are_words() {
        assert_eq!(told("Ganache and choux. We used a tig welder, and the TIG welder broke."), []);
        assert_eq!(told("The bain-marie is hot. Mise en place first."), []);
        assert_eq!(told("IPhone is nice."), [("IPhone".into(), "iPhone".into())]);
    }

    #[test]
    fn low_is_never_made_high() {
        let offered = |text: &str| told(text).into_iter().map(|(_, to)| to).collect::<Vec<_>>();
        assert_eq!(offered("She has hypotension and hypoglycaemia, or hypoventilation."), Vec::<String>::new());
        assert_eq!(offered("She has hypotenson today."), ["hypotension"]);
        assert_eq!(offered("Hypotenson is bad."), ["Hypotension"]);
        assert_eq!(offered("He has hypertenson today."), ["hypertension"]);
    }

    #[test]
    fn the_medicine_that_was_meant_is_offered() {
        assert_eq!(told("He takes prednisolon now."), [("prednisolon".into(), "prednisolone".into())]);
    }

    #[test]
    fn what_is_dangerous_to_mix_up_is_asked_about() {
        let asked = |was: &str, offers: &[&str]| {
            let offers = offers.iter().map(|o| o.to_string()).collect();
            let mut found = vec![Found { start: 0, end: was.len(), kind: Kind::Spelling, why: String::new(), offers, sure: true }];
            ask_which(was, &mut found);
            (found[0].sure, found.remove(0).offers)
        };
        assert_eq!(asked("propan", &["propane"]), (true, vec!["propane".to_string()]));
        assert_eq!(asked("propanel", &["propane"]), (false, vec!["propane".to_string(), "propanol".to_string()]));
        assert_eq!(asked("becuase", &["because"]), (true, vec!["because".to_string()]));
        assert_eq!(told("The heart was in asystole. She has dysphasia, and he takes lorazepam."), []);
        assert_eq!(told("The scaffolder and the banksman moved the plasterboards."), []);
    }

    #[test]
    fn a_title_is_no_shop() {
        assert_eq!(told("Dear Ms. Ryan, we met at M&S."), []);
    }

    #[test]
    fn every_word_is_left_alone() {
        // Alone on its line, and many lines at once: one at a time takes a minute.
        let words: Vec<&str> = names().values().filter(|name| name.also).map(|name| name.written).collect();
        for some in words.chunks(100) {
            let text: String = some.iter().map(|word| format!("I read about {word} there.\n\n")).collect();
            let marked: Vec<String> = told(&text).into_iter().map(|(was, _)| was).filter(|was| some.iter().any(|word| word.contains(was.as_str()))).collect();
            assert_eq!(marked, Vec::<String>::new());
        }
    }

    #[test]
    fn every_name_is_there_once() {
        let all: Vec<&str> = include_str!("names.txt").lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect();
        assert_eq!(super::names().len(), all.len());
        assert!(all.iter().all(|name| name.split(' ').count() <= super::LONGEST));
    }

    #[test]
    fn small_letters_are_not_changed_where_it_is_a_word() {
        for text in ["I ate a kiwi.", "We have a chicken coop.", "My boots are wet.", "Who is next?"] {
            assert_eq!(told(text), [], "{text}");
        }
    }
}
