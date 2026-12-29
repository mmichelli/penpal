//! Short forms and slang: "ASAP", "tbh", "rizz", "i.e.". Whoever writes one means it, so none is written out or called a misspelling.
//! Only the stops that belong in "i.e." and "e.g." are put back, and "ect." becomes "etc.".

use erle_core::check::{Found, Kind};

/// Left as they are, in small letters and in capitals.
const MEANT: &[&str] = &[
    "aka", "asap", "atm", "bbl", "bff", "brb", "btw", "diy", "dm", "etc", "eta", "faq", "ffs", "fomo", "ftw", "fwiw", "fyi", "gcse", "gg",
    "hmu", "idc", "idk", "iirc", "ikr", "ily", "imho", "imo", "irl", "jk", "lmao", "lmk", "lol", "ngl", "np", "nvm", "omg", "omw", "pe",
    "pls", "plz", "pov", "ps", "rofl", "rsvp", "smh", "tba", "tbc", "tbf", "tbh", "tgif", "thx", "tldr", "tmi", "ttyl", "ty", "wfh", "wtf",
    "wyd", "yolo",
];

/// Right words that the dictionary lacks, or knows only as an American one.
const RIGHT: &[&str] = &[
    "barbeque", "barbeques", "benefitted", "benefitting", "biodiesel", "biofuel", "biofuels", "biogas", "bootcamp",
    "bootcamps", "cardstock", "chai", "chakra", "chakras", "chillies", "coworking", "crore", "crores", "cybercrime",
    "dependant", "dependants", "doggie", "doggies", "dreamed", "ebook", "ebooks", "ecommerce", "elearning", "esports",
    "eyeshadow", "eyeshadows", "fairtrade", "fairytale", "fairytales", "focussed", "focussing", "fulfilled",
    "fulfilling", "gelato", "glamping", "goodie", "goodies", "graphene", "helpdesk", "homestay", "improv",
    "infrastructures", "innings", "lakh", "lakhs", "masala", "matchday", "mixtape", "mixtapes", "multifunctional",
    "paneer", "paver", "pavers", "pharma", "photoshoot", "photoshoots", "playmaker", "printable", "printables",
    "prosecco", "psychosocial", "reflux", "refocussed", "roundtable", "signup", "signups", "soya", "storyline",
    "storylines", "tahini", "telehealth", "timeframe", "timeframes", "treehouse", "treehouses", "videographer",
    "voiceover", "voiceovers", "webpage", "webpages", "wellbeing", "whitepaper", "winemaking", "wishlist", "wishlists",
];

/// Slang that the dictionary lacks. Not here, since they are slips in ordinary words more often: "owt" (two), "fam" (farm), "oof" (of).
const SLANG: &[&str] = &[
    "afk", "bae", "bants", "bougie", "boujee", "brekkie", "bruh", "bruv", "bussin", "cheugy", "coulda", "coz", "cuz", "deffo", "defo",
    "delulu", "finna", "girlboss", "glowup", "goated", "grandad", "griefing", "hangry", "highkey", "ick", "lolz", "lowkey", "mandem",
    "mansplain", "mansplaining", "mardy", "minging", "nan", "nerfed", "nocap", "obvs", "periodt", "poggers", "probs", "rizz", "sesh",
    "shoulda", "skibidi", "sksk", "soz", "staycation", "uni", "uwu", "wagwan", "whatevs", "woulda", "yeet", "yeeted",
];

/// Half written, whole, and what it says.
const HALF: &[(&str, &str, &str)] = &[
    ("ie", "i.e.", "i.e. means \"that is\""),
    ("i.e", "i.e.", "i.e. means \"that is\""),
    ("ie.", "i.e.", "i.e. means \"that is\""),
    ("eg", "e.g.", "e.g. means \"for example\""),
    ("e.g", "e.g.", "e.g. means \"for example\""),
    ("eg.", "e.g.", "e.g. means \"for example\""),
    ("ect", "etc.", "etc. means \"and so on\""),
    ("ect.", "etc.", "etc. means \"and so on\""),
];

/// `yours` says whether somebody has said that a word is right as it is.
pub fn put_right(text: &str, found: &mut Vec<Found>, yours: impl Fn(&str) -> bool) {
    let letters: Vec<char> = text.chars().collect();
    let mut at = 0;
    for run in letters.split(|c| c.is_whitespace()) {
        let (start, next) = (at, at + run.len() + 1);
        at = next;
        let skip = run.iter().take_while(|c| !c.is_alphanumeric()).count();
        let long = run.iter().rposition(|c| c.is_alphanumeric() || *c == '.').map_or(0, |last| last + 1);
        if skip >= long {
            continue;
        }
        let (start, word) = (start + skip, run[skip..long].iter().collect::<String>());
        let bare = word.trim_end_matches('.');
        let on = |f: &Found, end: usize| f.start < end && f.end > start;
        if let Some((_, whole, says)) = HALF.iter().find(|(half, ..)| *half == word).filter(|_| !yours(bare)) {
            let end = start + word.chars().count();
            // The stop in it does not end the sentence, so the next word needs no capital.
            found.retain(|f| !on(f, end) && !(word.ends_with('.') && f.start == next && f.kind == Kind::Marks && only_a_capital(&letters, f)));
            found.push(Found { start, end, kind: Kind::Marks, why: (*says).into(), offers: vec![(*whole).into()], sure: true });
        } else if meant(bare) {
            let end = start + bare.chars().count();
            // What stands after it can still be missing: "fyi, the shop is shut".
            found.retain(|f| !on(f, end) || f.offers.first().is_some_and(|to| to.trim_end_matches([',', '?', '.']) == bare));
        }
    }
    found.sort_by_key(|f| f.start);
}

/// In small letters, in capitals, or with one capital, as where a sentence begins.
fn meant(word: &str) -> bool {
    let small = word.to_lowercase();
    let after_first: String = word.chars().skip(1).collect();
    let evenly = word == word.to_uppercase() || after_first == after_first.to_lowercase();
    evenly && (MEANT.contains(&&small[..]) || SLANG.contains(&&small[..]) || RIGHT.contains(&&small[..]))
}

fn only_a_capital(letters: &[char], found: &Found) -> bool {
    let was: String = letters[found.start..found.end].iter().collect();
    found.offers.first().is_some_and(|to| to.to_lowercase() == was.to_lowercase())
}

#[cfg(test)]
mod tests {
    use crate::Engine;

    fn told(text: &str) -> Vec<(String, String)> {
        let found = Engine::default().check(text, None);
        found.into_iter().map(|f| (text.chars().skip(f.start).take(f.end - f.start).collect(), f.offers.first().cloned().unwrap_or_default())).collect()
    }

    #[test]
    fn what_was_shortened_on_purpose_stays() {
        for text in ["Please call me ASAP.", "I will do it asap.", "IDK what to do, tbh.", "LOL, that is funny.", "Lol, that is funny.", "He has so much rizz.", "Bruh, that was lowkey good.", "My nan made brekkie before uni.", "We need pens, paper etc for school."] {
            assert_eq!(told(text), [], "{text}");
        }
    }

    #[test]
    fn a_slip_is_not_slang() {
        assert_eq!(told("I have owt dogs.").len(), 1);
    }

    #[test]
    fn the_stops_are_put_back() {
        for (text, was, to) in [
            ("Bring fruit, i.e apples and pears.", "i.e", "i.e."),
            ("Bring fruit, ie apples and pears.", "ie", "i.e."),
            ("Bring fruit, ie. apples and pears.", "ie.", "i.e."),
            ("Bring a snack (eg an apple).", "eg", "e.g."),
            ("Bring a snack, e.g an apple.", "e.g", "e.g."),
            ("We need pens, paper ect.", "ect.", "etc."),
        ] {
            assert_eq!(told(text), [(was.to_string(), to.to_string())], "{text}");
        }
        for text in ["Bring fruit, i.e. apples and pears.", "Bring a snack, e.g. an apple."] {
            assert_eq!(told(text), [], "{text}");
        }
    }

    #[test]
    fn right_words_are_left_alone() {
        for text in ["She fulfilled her dream.", "I dreamed of a treehouse.", "We focussed on wellbeing.", "It is a fulfilling job."] {
            assert!(crate::Engine::default().check(text, None).is_empty(), "{text}");
        }
        assert!(!crate::Engine::default().check("She fulfiled it.", None).is_empty());
    }
}
