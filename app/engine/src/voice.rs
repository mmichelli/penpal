//! "The window was broken" says what happened, and not who did it. When somebody asks for it, the sentence is turned
//! round: "The boys broke the window". Most such sentences never say who, and then the one who writes is asked.
//!
//! Only a plain sentence is turned round. Whatever these rules are not sure of is left as it is.

use harper_core::spell::{Dictionary, FstDictionary};
use harper_core::{Document, IrregularNouns, IrregularVerbs};
use harper_pos_utils::UPOS;

/// A sentence that can be turned round. Places are counted in letters of the text.
#[derive(Debug, Clone, PartialEq)]
pub struct Passive {
    pub start: usize,
    pub end: usize,
    /// "was broken": where that stands.
    pub said: (usize, usize),
    /// Who did it, when the sentence says so: "the dog", or "he" for "by him".
    pub who: Option<String>,
    lead: String,
    verb: Verb,
    /// "quickly" in "was quickly eaten".
    how: String,
    what: String,
    rest: String,
}

/// What stands before the word for what was done, and how it changes when someone does it.
#[derive(Debug, Clone, PartialEq)]
struct Verb {
    /// "break", "broke", "broken".
    base: String,
    past: String,
    done: String,
    time: Time,
    not: bool,
    /// "after" in "was looked after".
    with: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Time {
    Now,
    Then,
    /// "is being", "was being".
    Going { then: bool },
    /// "has been" or "had been".
    Been { then: bool },
    /// "will be", "can be".
    May(String),
    /// "might have been".
    MayHave(String),
    /// "has to be", "needs to be", "had to be".
    Must(&'static str),
}

#[derive(Debug, Clone)]
struct Word {
    start: usize,
    end: usize,
    text: String,
    small: String,
    tag: Option<UPOS>,
    /// A word, and not a mark.
    word: bool,
}

const MAY: &[&str] = &["will", "would", "can", "could", "shall", "should", "may", "might", "must"];

/// These say how something is, or what somebody feels, more often than what was done.
const STATES: &[&str] = &[
    "advanced", "associated", "complicated", "connected", "crowded", "dated", "detailed", "disabled", "dressed", "drunk",
    "educated", "engaged", "entitled", "experienced", "expired", "faced", "finished", "involved", "known", "learned", "limited",
    "lost", "meant", "mistaken", "obliged", "opposed", "overpriced", "prepared", "qualified", "related", "set", "skilled",
    "stuck", "talented", "unemployed", "wounded",
];

/// What somebody feels.
const FEELS: &[&str] = &[
    "amazed", "annoyed", "appalled", "ashamed", "bored", "concerned", "confused", "convinced", "dedicated", "delighted",
    "depressed", "determined", "devoted", "disappointed", "embarrassed", "excited", "exhausted", "frightened", "frustrated",
    "impressed", "interested", "motivated", "overjoyed", "pleased", "relaxed", "relieved", "saddened", "satisfied", "scared", "shocked",
    "stressed", "surprised", "thrilled", "tired", "upset", "worried",
];

/// What happens again and again.
const OFTEN: &[&str] = &[
    "always", "often", "usually", "normally", "never", "sometimes", "every", "each", "daily", "weekly", "monthly", "yearly", "regularly",
    "rarely", "seldom", "frequently", "mondays", "tuesdays", "wednesdays", "thursdays", "fridays", "saturdays", "sundays",
];

/// Nobody does these to anybody, or not in these words.
const NEVER: &[&str] = &["accustomed", "based", "born", "broke", "divorced", "gone", "inclined", "located", "married", "retired", "situated", "supposed", "used"];

/// After what was done, and before who did it, these belong to the word for it: "was looked after by".
const WITH: &[&str] = &["after", "at", "for", "into", "upon", "to", "with", "on", "about", "of", "over", "through"];

/// With "it" these go last: "took it away".
const LOOSE: &[&str] = &["up", "down", "off", "on", "out", "away", "back", "over", "in"];

/// Where the place of the one who did it is, these are not who: "by Friday", "by the window", "by then".
const WHEN: &[&str] = &[
    "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "january", "february", "march", "april",
    "may", "june", "july", "august", "september", "october", "november", "december", "tomorrow", "tonight", "today", "now",
    "then", "midnight", "noon", "morning", "evening", "afternoon", "night", "end", "week", "month", "year", "weekend", "time",
    "deadline", "christmas", "easter", "lunchtime", "bedtime", "summer", "winter", "spring", "autumn", "start", "beginning",
];
const HOW: &[&str] = &[
    "hand", "force", "mistake", "accident", "email", "post", "mail", "phone", "bus", "car", "train", "plane", "boat", "bike",
    "air", "sea", "law", "default", "chance", "name", "heart", "fax", "letter", "telephone", "way", "means", "far", "side",
    "design", "definition", "cheque", "check", "card", "itself", "himself", "herself", "themselves", "myself", "yourself",
    "ourselves",
];
const WHERE: &[&str] = &["window", "door", "road", "river", "sea", "lake", "gate", "roadside", "entrance", "fire", "fireplace", "bed", "sink"];

/// A sentence with one of these before the verb is more than one, or a question.
const JOINS: &[&str] = &["who", "whom", "whose", "which", "that", "what", "when", "where", "why", "how", "if", "because", "while", "although", "whether"];

fn words(text: &str) -> Vec<Word> {
    let doc = Document::new_plain_english(text, &FstDictionary::curated());
    let letters: Vec<char> = text.chars().collect();
    let mut words: Vec<Word> = Vec::new();
    for t in doc.tokens().filter(|t| !t.kind.is_whitespace()) {
        let said: String = letters[t.span.start..t.span.end.min(letters.len())].iter().collect();
        if said.trim().is_empty() && !said.contains('\n') {
            continue;
        }
        let tag = [
            UPOS::ADJ, UPOS::ADP, UPOS::ADV, UPOS::AUX, UPOS::CCONJ, UPOS::DET, UPOS::NOUN, UPOS::NUM, UPOS::PART, UPOS::PRON,
            UPOS::PROPN, UPOS::PUNCT, UPOS::SCONJ, UPOS::VERB,
        ];
        words.push(Word {
            start: t.span.start,
            end: t.span.end,
            small: said.to_lowercase().replace('’', "'"),
            word: said.chars().any(char::is_alphanumeric),
            tag: tag.into_iter().find(|tag| t.kind.is_upos(*tag)),
            text: said,
        });
    }
    words
}

/// The passive in the sentence that holds this place, if it is one that can be turned round.
pub fn passive(text: &str, place: usize) -> Option<Passive> {
    let all = words(text);
    let parts = sentences(&all);
    let last = parts.len().checked_sub(1)?;
    let at = parts.iter().position(|part| place <= part[part.len() - 1].end).unwrap_or(last);
    (at == 0 || place >= parts[at][0].start).then(|| turn(text, parts[at])).flatten()
}

/// All that can be turned round.
pub fn passives(text: &str) -> Vec<Passive> {
    let all = words(text);
    sentences(&all).into_iter().filter_map(|part| turn(text, part)).collect()
}

/// Who may have done it, the likeliest first, and never nobody: a name before it, then "we" or "she" before it, then "They".
pub fn likely(text: &str, passive: &Passive) -> Vec<String> {
    let all = words(text);
    let to: Vec<&str> = all.iter().filter(|w| w.start >= passive.start && w.end <= passive.said.0).map(|w| w.small.as_str()).collect();
    let mut who = named_before(text, passive.start);
    // "John fell. He was pushed.": that is most likely John.
    if to.iter().any(|w| matches!(*w, "he" | "she")) && !who.is_empty() {
        who.remove(0);
    }
    // "John fell. John was pushed.": it was somebody else.
    who.retain(|one| !one.split(' ').all(|part| to.contains(&part.to_lowercase().as_str())));
    let said = all.iter().rev().filter(|w| w.end <= passive.start).find_map(|w| match w.small.as_str() {
        "i" => Some("I"),
        "we" => Some("We"),
        "he" => Some("He"),
        "she" => Some("She"),
        "they" => Some("They"),
        _ => None,
    });
    who.extend(said.filter(|one| !to.contains(&one.to_lowercase().as_str())).map(str::to_string));
    if who.is_empty() {
        who.push(if to.contains(&"they") { "We" } else { "They" }.to_string());
    }
    who
}

/// Who the text names before this place, the nearest first: "John", "the dog".
fn named_before(text: &str, place: usize) -> Vec<String> {
    const MOST: usize = 3;
    // "In London", "on Monday": where and when, and not who.
    let whereabouts = ["in", "at", "from", "to", "near", "on", "of", "since", "until", "for"];
    let own = ["the", "a", "an", "my", "our", "his", "her", "their", "your"];
    let all = words(text);
    let before = &all[..all.iter().take_while(|w| w.end <= place).count()];
    let name = |w: &Word| w.word && w.text.starts_with(char::is_uppercase) && w.tag == Some(UPOS::PROPN) && !WHEN.contains(&w.small.as_str());
    let first = |at: usize| at == 0 || !before[at - 1].word && before[at - 1].text != "," && before[at - 1].text != "-";
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut at = 0;
    while at < before.len() {
        let mut end = at;
        if name(&before[at]) {
            while end < before.len() && name(&before[end]) {
                end += 1;
            }
            if at == 0 || !whereabouts.contains(&before[at - 1].small.as_str()) {
                found.push((at, before[at..end].iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")));
            }
        } else if first(at) && own.contains(&before[at].small.as_str()) {
            // "The big dog barked": what a sentence begins with, up to its verb.
            end += 1;
            while end < before.len() && end < at + 4 && matches!(before[end].tag, Some(UPOS::ADJ | UPOS::NOUN)) {
                end += 1;
            }
            let does = before.get(end).is_some_and(|w| matches!(w.tag, Some(UPOS::VERB | UPOS::AUX)));
            if does && before[end - 1].tag == Some(UPOS::NOUN) {
                let which = match before[at].small.as_str() {
                    "a" | "an" => "the",
                    same => same,
                };
                let rest = before[at + 1..end].iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
                found.push((at, format!("{which} {rest}")));
            }
        }
        at = end.max(at + 1);
    }
    let mut out: Vec<String> = Vec::new();
    for (_, who) in found.into_iter().rev() {
        if out.len() < MOST && !out.iter().any(|one| one.eq_ignore_ascii_case(&who)) {
            out.push(who);
        }
    }
    out
}

fn sentences(all: &[Word]) -> Vec<&[Word]> {
    let ends = |w: &Word| w.text.contains('\n') || matches!(w.text.as_str(), "." | "!" | "?" | "…" | "...");
    // "Mr. Smith": what stands there is more than these rules can read.
    let titles = [
        "mr", "mrs", "ms", "dr", "st", "prof", "etc", "no", "vs", "inc", "ltd", "co", "jan", "feb", "mar", "apr", "jun", "jul", "aug",
        "sept", "sep", "oct", "nov", "dec",
    ];
    if all.windows(2).any(|w| w[1].text == "." && titles.contains(&w[0].small.as_str()) && w[0].end == w[1].start) {
        return Vec::new();
    }
    all.split_inclusive(ends).collect()
}

fn turn(text: &str, sentence: &[Word]) -> Option<Passive> {
    let (stop, s) = match sentence.last()? {
        last if !last.word => (last.text.trim().to_string(), &sentence[..sentence.len() - 1]),
        _ => (String::new(), sentence),
    };
    let apart = |at: usize| s[at].text == "-" && (at > 0 && s[at - 1].end < s[at].start || s.get(at + 1).is_some_and(|w| w.start > s[at].end));
    if (0..s.len()).any(apart) {
        return None;
    }
    // Quotes, brackets and the like hold more than a plain sentence.
    if stop == "?" || s.len() < 3 || s.iter().any(|w| !w.word && !matches!(w.text.as_str(), "," | "-" | "'" | "’" | "%" | "£" | "$" | "€")) {
        return None;
    }
    let letters: Vec<char> = text.chars().collect();
    let said = |from: usize, to: usize| if from < to { letters[s[from].start..s[to - 1].end].iter().collect::<String>() } else { String::new() };

    let (be, done, time, not, how) = (1..s.len()).find_map(|at| chain(s, at))?;
    let (base, past) = parts(&s[done].small)?;
    let much = how.split(' ').any(|w| matches!(w, "so" | "too" | "very" | "well" | "quite" | "really" | "pretty" | "more" | "most"));
    if much || NEVER.contains(&s[done].small.as_str()) {
        return None;
    }

    // What it was done to: everything before the verb, but for "Yesterday," or "In May,".
    let from = (0..be).rfind(|&at| s[at].text == "," && s[at + 1].start > s[at].end).map_or(0, |at| at + 1);
    let lead_ok = from == 0 || s[..from].iter().all(|w| w.tag != Some(UPOS::VERB) && w.tag != Some(UPOS::AUX)) && from <= 7 && starts_a_lead(&s[0]);
    let from = if from == 0 && s.len() > 2 && matches!(s[0].small.as_str(), "and" | "but" | "so" | "then" | "also" | "yesterday" | "today") { 1 } else { from };
    let what = &s[from..be];
    let odd = |w: &Word| JOINS.contains(&w.small.as_str()) && !(w.small == "that" && w.start == what[0].start) || matches!(w.tag, Some(UPOS::VERB | UPOS::AUX | UPOS::SCONJ));
    if what.is_empty() || !lead_ok || what.iter().any(odd) || matches!(what[0].small.as_str(), "there" | "here" | "not" | "to") {
        return None;
    }
    // "The sooner it is done, the better", and what is so long that nobody would want it after the verb.
    let sooner = what.len() > 1 && what[0].small == "the" && matches!(what[1].small.as_str(), "sooner" | "more" | "less" | "better" | "later" | "faster");
    if sooner || what.len() > 12 {
        return None;
    }
    let named = |w: &Word| matches!(w.tag, Some(UPOS::NOUN | UPOS::PROPN | UPOS::PRON | UPOS::NUM | UPOS::DET));
    if !named(what.last()?) || matches!(what[0].tag, Some(UPOS::ADP | UPOS::ADV)) && !what.get(1).is_some_and(|w| w.text.starts_with(|c: char| c.is_ascii_digit())) {
        return None;
    }

    // Who did it.
    let mut after = done + 1;
    let mut with = String::new();
    let last = |at: usize| at + 1 == s.len();
    let by = |at: usize| s.get(at).is_some_and(|w| w.small == "by");
    if s.get(after).is_some_and(|w| WITH.contains(&w.small.as_str()) || LOOSE.contains(&w.small.as_str())) && (by(after + 1) || last(after) || s[after + 1].small == "as") {
        with = s[after].small.clone();
        after += 1;
    }
    let mut who = None;
    let mut rest = said(after, s.len());
    if let Some(at) = (after..s.len()).find(|&at| by(at)) {
        // "By IBM" at the end of a long sentence can belong to another verb, and two of them are a list.
        let far = s[after..at].iter().any(|w| matches!(w.tag, Some(UPOS::VERB | UPOS::AUX)));
        if far || s[at + 1..].iter().any(|w| w.small == "by") {
            return None;
        }
        match someone(s, at + 1) {
            Some(to) if !goes_on(s, at + 1, to) => return None,
            Some(to) => {
                who = Some(as_doer(&said(at + 1, to), &s[at + 1]));
                rest = [said(after, at), said(to, s.len())].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
                rest = rest.replace(" ,", ",");
            }
            None if doubtful(s, at + 1) => return None,
            None => {}
        }
    }
    // "The work is finished" is how it is. "It must be finished" and "it was finished by Tom" are what is done.
    // "The file is attached" is how it is too, but for what is done again and again: "it is often fed", "every day".
    let word = s[done].small.as_str();
    let often = s.iter().any(|w| OFTEN.contains(&w.small.as_str()));
    let state = match time {
        Time::Now => !often || STATES.contains(&word) || FEELS.contains(&word),
        Time::Then => STATES.contains(&word) || FEELS.contains(&word),
        _ => FEELS.contains(&word),
    };
    let person = |w: &Word| matches!(w.small.as_str(), "i" | "you" | "he" | "she" | "we" | "they");
    if who.is_none() && (state || word == "done" && person(&what[0])) {
        return None;
    }
    // "was washed and ironed", "was built and sold it": two things were done.
    let next = s[after..].iter().position(|w| matches!(w.small.as_str(), "and" | "or" | "but"));
    if next.is_some_and(|n| s[after + n..].iter().skip(1).any(|w| matches!(w.tag, Some(UPOS::VERB | UPOS::AUX)) || parts(&w.small).is_some())) {
        return None;
    }
    let mut what = as_done_to(&said(from, be), &what[0], what.len());
    // "It was decided that ...": "it" stands for what comes.
    if what == "it" && s.get(after).is_some_and(|w| w.small == "that") {
        what.clear();
    } else if what == "it" && s[after..].iter().any(|w| w.small == "that") {
        return None;
    }
    // "We were made to feel welcome", but "they made us feel welcome".
    if s[done].small == "made" {
        rest = rest.strip_prefix("to ").map(str::to_string).unwrap_or(rest);
    }
    let mut lead = said(0, from);
    if !lead.is_empty() {
        lead.push(' ');
    }
    Some(Passive {
        start: s[0].start,
        end: sentence.last()?.end - usize::from(sentence.last()?.text.contains('\n')) * sentence.last()?.text.chars().count(),
        said: (s[be].start, s[after - 1].end),
        who,
        lead,
        verb: Verb { base, past, done: s[done].small.clone(), time, not, with },
        how,
        what,
        rest: format!("{}{}{}", if rest.is_empty() || rest.starts_with(',') { "" } else { " " }, rest, stop),
    })
}

fn starts_a_lead(first: &Word) -> bool {
    matches!(first.tag, Some(UPOS::ADP | UPOS::ADV)) || WHEN.contains(&first.small.as_str()) || matches!(first.small.as_str(), "last" | "this" | "yesterday" | "one" | "every")
}

/// The words for time from here to what was done: where they begin, where it is, the time, "not", and how it was done.
fn chain(s: &[Word], from: usize) -> Option<(usize, usize, Time, bool, String)> {
    let small = |at: usize| s.get(at).map_or("", |w| w.small.as_str());
    let mut at = from;
    let mut not = false;
    let mut how: Vec<String> = Vec::new();
    let mut skip = |at: &mut usize| {
        while let Some(w) = s.get(*at) {
            if w.small == "not" {
                not = true;
            } else if w.tag == Some(UPOS::ADV) && !matches!(w.small.as_str(), "by" | "to") || matches!(w.small.as_str(), "just" | "already" | "never" | "always" | "also" | "still") {
                how.push(w.small.clone());
            } else {
                break;
            }
            *at += 1;
        }
    };
    let first = small(at).to_string();
    let (first, negated) = match first.strip_suffix("n't") {
        Some("wo") => ("will".to_string(), true),
        Some("ca") => ("can".to_string(), true),
        Some(rest) => (rest.to_string(), true),
        None => (first, false),
    };
    at += 1;
    skip(&mut at);
    let time = match first.as_str() {
        "is" | "are" | "am" | "was" | "were" => {
            let then = first.starts_with('w');
            if small(at) == "being" {
                at += 1;
                Time::Going { then }
            } else if then {
                Time::Then
            } else {
                Time::Now
            }
        }
        "has" | "have" | "had" if small(at) == "been" => {
            at += 1;
            Time::Been { then: first == "had" }
        }
        "has" | "have" | "had" | "need" | "needs" | "needed" if small(at) == "to" && small(at + 1) == "be" => {
            at += 2;
            Time::Must(match first.as_str() {
                "has" | "have" => "have to",
                "had" => "had to",
                "needed" => "needed to",
                _ => "need to",
            })
        }
        may if MAY.contains(&may) && small(at) == "be" => {
            at += 1;
            Time::May(may.to_string())
        }
        may if MAY.contains(&may) && small(at) == "have" && small(at + 1) == "been" => {
            at += 2;
            Time::MayHave(may.to_string())
        }
        _ => return None,
    };
    skip(&mut at);
    let w = s.get(at)?;
    // "Was broken" is often taken for how something is, so the form of the word tells, and not its kind alone.
    let ok = !matches!(w.tag, Some(UPOS::NOUN | UPOS::PROPN | UPOS::ADP | UPOS::DET | UPOS::PRON | UPOS::NUM)) && parts(&w.small).is_some();
    let noun_next = w.tag == Some(UPOS::ADJ) && s.get(at + 1).is_some_and(|n| matches!(n.tag, Some(UPOS::NOUN | UPOS::ADJ)));
    if !ok || noun_next || (matches!(time, Time::Must(_)) && (not || negated)) {
        return None;
    }
    Some((from, at, time, not || negated, how.join(" ")))
}

/// Where the one who did it ends, when it is someone or something that can do things.
fn someone(s: &[Word], from: usize) -> Option<usize> {
    let mut at = from;
    let mut named = false;
    while let Some(w) = s.get(at) {
        let joins = matches!(w.small.as_str(), "of" | "and" | "'s" | "&") && named && s.get(at + 1).is_some_and(|n| matches!(n.tag, Some(UPOS::NOUN | UPOS::PROPN | UPOS::DET | UPOS::PRON | UPOS::ADJ)));
        match w.tag {
            _ if joins => named = false,
            Some(UPOS::NOUN | UPOS::PROPN) => named = true,
            Some(UPOS::PRON) if !named && !JOINS.contains(&w.small.as_str()) => named = true,
            Some(UPOS::DET | UPOS::ADJ | UPOS::NUM) if !named => {}
            _ => break,
        }
        at += 1;
    }
    let last = s.get(at.checked_sub(1)?)?;
    // "By working hard" is how.
    if s[from].small.len() > 5 && s[from].small.ends_with("ing") {
        return None;
    }
    let never = |list: &[&str]| s[from..at].iter().any(|w| list.contains(&w.small.as_str()));
    // "By a man who ..." and "by asking" say more than who.
    let more = s.get(at).is_some_and(|w| JOINS.contains(&w.small.as_str()) || matches!(w.tag, Some(UPOS::VERB | UPOS::AUX)));
    (named && at > from && !more && !never(WHEN) && !HOW.contains(&last.small.as_str()) && !WHERE.contains(&last.small.as_str()) && !s[from].text.starts_with(|c: char| c.is_ascii_digit())).then_some(at)
}

/// Whether the sentence clearly goes on after the one who did it. "By the assault on the city": there it does not.
fn goes_on(s: &[Word], from: usize, to: usize) -> bool {
    let Some(next) = s.get(to) else { return true };
    let pronoun = to == from + 1 && matches!(s[from].small.as_str(), "me" | "you" | "him" | "her" | "it" | "us" | "them");
    let time = s[to..].iter().take(4).any(|w| WHEN.contains(&w.small.as_str()) || OFTEN.contains(&w.small.as_str()) || w.text.starts_with(|c: char| c.is_ascii_digit()));
    match next.small.as_str() {
        "," => s.get(to + 1).is_some_and(|w| matches!(w.small.as_str(), "but" | "so" | "because")),
        "as" | "to" | "when" | "while" | "after" | "before" | "because" | "until" | "since" | "yesterday" | "today" | "last" | "this" | "during" | "but" | "so" | "again" => true,
        "on" | "in" | "at" | "for" | "every" => pronoun || time,
        _ => pronoun && next.word,
    }
}

/// "By" and something that could be who, but that these rules cannot read.
fn doubtful(s: &[Word], from: usize) -> bool {
    let sure = |w: &Word| [WHEN, HOW, WHERE].iter().any(|l| l.contains(&w.small.as_str())) || w.text.starts_with(|c: char| c.is_ascii_digit());
    // "By 2012" is when. "By 20 pounds" and "by 2 officials" look the same here.
    if s.get(from).is_some_and(|w| w.text.starts_with(|c: char| c.is_ascii_digit())) {
        return s.get(from + 1).is_some_and(|w| w.word);
    }
    let doing = s.get(from).is_some_and(|w| w.small.len() > 5 && w.small.ends_with("ing"));
    !doing && !s[from..].iter().take(4).any(sure)
}

/// "Me" did it: "I".
fn as_doer(who: &str, first: &Word) -> String {
    let one = match who.to_lowercase().as_str() {
        "me" => "I",
        "him" => "he",
        "her" => "she",
        "us" => "we",
        "them" => "they",
        _ => "",
    };
    if !one.is_empty() {
        return one.to_string();
    }
    let _ = first;
    who.to_string()
}

/// "I" was seen: "me". The first word of a sentence gets its small letter back, but for a name.
fn as_done_to(what: &str, first: &Word, long: usize) -> String {
    if long == 1 {
        let one = match first.small.as_str() {
            "i" => "me",
            "he" => "him",
            "she" => "her",
            "we" => "us",
            "they" => "them",
            _ => "",
        };
        if !one.is_empty() {
            return one.to_string();
        }
    }
    lowered(what, first.tag == Some(UPOS::PROPN) || !FstDictionary::curated().contains_exact_word_str(&first.small))
}

fn lowered(text: &str, name: bool) -> String {
    let first = text.split_whitespace().next().unwrap_or("");
    let shouted = first.chars().count() > 1 && first.chars().skip(1).any(char::is_uppercase);
    if name || shouted || first == "I" || first.starts_with("I'") {
        return text.to_string();
    }
    let mut letters = text.chars();
    letters.next().map(|c| c.to_lowercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

fn raised(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|c| c.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

/// "Broken" is from "break", and yesterday it "broke".
fn parts(done: &str) -> Option<(String, String)> {
    let odd = IrregularVerbs::curated();
    let words = FstDictionary::curated();
    let verb = |base: &str| words.get_word_metadata_str(base).is_some_and(|m| m.is_verb_lemma());
    // The table holds some that are only used in one way: these are the everyday ones it lacks or doubles.
    if let Some((base, past)) = [("read", "read"), ("put", "put"), ("cut", "cut"), ("hit", "hit"), ("hurt", "hurt"), ("shut", "shut"), ("let", "let"), ("set", "set")].iter().find(|p| p.0 == done) {
        return Some((base.to_string(), past.to_string()));
    }
    let known = ODD.iter().find(|(_, _, pp)| *pp == done).map(|(base, past, _)| (base.to_string(), past.to_string()));
    if known.is_some() {
        return known;
    }
    if let Some(base) = odd.get_lemma_for_preterite(done) {
        if odd.get_past_participle_for_lemma(base) == Some(done) {
            return Some((base.to_string(), done.to_string()));
        }
        return None;
    }
    let stem = done.strip_suffix("ed")?;
    let mut tries = vec![format!("{stem}e"), stem.to_string()];
    let end: Vec<char> = stem.chars().rev().take(2).collect();
    if end.len() == 2 && end[0] == end[1] {
        // "Stopped" is from "stop", but "called" is from "call".
        tries.push(stem[..stem.len() - 1].to_string());
        tries.swap(0, 1);
    }
    if let Some(s) = stem.strip_suffix('i') {
        tries = vec![format!("{s}y")];
    }
    // "Visited" is from "visit", and "visite" is no word.
    tries.into_iter().find(|t| t.len() > 1 && verb(t)).map(|base| (base, done.to_string()))
}

/// Those whose two forms differ, so that the last one tells what they come from.
const ODD: &[(&str, &str, &str)] = &[
    ("beat", "beat", "beaten"), ("begin", "began", "begun"), ("bite", "bit", "bitten"), ("blow", "blew", "blown"),
    ("break", "broke", "broken"), ("choose", "chose", "chosen"), ("do", "did", "done"), ("draw", "drew", "drawn"),
    ("drink", "drank", "drunk"), ("drive", "drove", "driven"), ("eat", "ate", "eaten"), ("forbid", "forbade", "forbidden"),
    ("forget", "forgot", "forgotten"), ("forgive", "forgave", "forgiven"), ("freeze", "froze", "frozen"),
    ("give", "gave", "given"), ("grow", "grew", "grown"), ("hide", "hid", "hidden"), ("know", "knew", "known"),
    ("overthrow", "overthrew", "overthrown"), ("overtake", "overtook", "overtaken"), ("ride", "rode", "ridden"),
    ("ring", "rang", "rung"), ("run", "ran", "run"), ("see", "saw", "seen"), ("sew", "sewed", "sewn"), ("shake", "shook", "shaken"),
    ("show", "showed", "shown"), ("sing", "sang", "sung"), ("sink", "sank", "sunk"), ("speak", "spoke", "spoken"),
    ("steal", "stole", "stolen"), ("swear", "swore", "sworn"), ("take", "took", "taken"), ("tear", "tore", "torn"), ("tell", "told", "told"),
    ("throw", "threw", "thrown"), ("undertake", "undertook", "undertaken"), ("wake", "woke", "woken"), ("wear", "wore", "worn"),
    ("weave", "wove", "woven"), ("write", "wrote", "written"), ("rewrite", "rewrote", "rewritten"), ("undo", "undid", "undone"),
    ("overcome", "overcame", "overcome"), ("withdraw", "withdrew", "withdrawn"), ("mistake", "mistook", "mistaken"),
];

/// "He breaks", "she watches", "it carries".
fn with_s(base: &str) -> String {
    let before = base.chars().rev().nth(1).unwrap_or('a');
    match base {
        "have" => "has".into(),
        "do" | "undo" | "go" => format!("{base}es"),
        _ if ["s", "x", "z", "ch", "sh"].iter().any(|e| base.ends_with(e)) => format!("{base}es"),
        _ if base.ends_with('y') && !"aeiou".contains(before) => format!("{}ies", &base[..base.len() - 1]),
        _ => format!("{base}s"),
    }
}

/// "Breaking", "making", "stopping": the letter is doubled where it is in "stopped".
fn with_ing(base: &str, past: &str) -> String {
    let last = base.chars().last().unwrap_or('a');
    let doubled = past == format!("{base}{last}ed")
        || ["run", "cut", "put", "hit", "set", "get", "win", "let", "shut", "begin", "forget", "sit", "dig", "spin", "forbid"].contains(&base);
    if let Some(stem) = base.strip_suffix("ie") {
        format!("{stem}ying")
    } else if doubled {
        format!("{base}{last}ing")
    } else if base.ends_with('e') && !["ee", "ye", "oe"].iter().any(|e| base.ends_with(e)) {
        format!("{}ing", &base[..base.len() - 1])
    } else {
        format!("{base}ing")
    }
}

/// Whether "is" goes with it, and not "are". "I" is told apart where it matters.
fn is_one(who: &str) -> bool {
    let small = who.to_lowercase();
    if matches!(small.as_str(), "i" | "you" | "we" | "they" | "these" | "those" | "both" | "many" | "several" | "some") || small.contains(" and ") || small.contains(" & ") {
        return false;
    }
    let head = small.split(" of ").next().unwrap_or("").split_whitespace().last().unwrap_or("").to_string();
    if matches!(head.as_str(), "people" | "police" | "children" | "men" | "women" | "parents" | "staff") || IrregularNouns::curated().get_singular_for_plural(&head).is_some() {
        return false;
    }
    let plural = FstDictionary::curated().get_word_metadata_str(&head).is_some_and(|m| m.is_plural_noun_only());
    let name = who.split(" of ").next().unwrap_or("").split_whitespace().last().unwrap_or("").starts_with(char::is_uppercase);
    !(plural && !(name && who.split_whitespace().count() == 1))
}

impl Passive {
    /// What to ask: "Who broke the window?" Of a long sentence only the first of it, where that says enough.
    pub fn asks(&self) -> String {
        const UNFINISHED: &[&str] = &["given", "made", "called", "named", "required", "referred", "assigned", "considered", "expected", "asked", "allowed", "forced", "supposed", "believed", "used", "needed", "put", "left", "freaked"];
        let ask = |rest: String| {
            let whole = Passive { lead: String::new(), rest, ..self.clone() }.by("who");
            format!("{}?", whole.trim_end_matches(['.', '!', '…', ' ']))
        };
        let fits = |q: &String| !self.what.is_empty() && q.chars().count() <= 60;
        let whole = Some(ask(self.rest.clone())).filter(fits);
        let first = || Some(ask(String::new())).filter(fits).filter(|_| !UNFINISHED.contains(&self.verb.done.as_str()));
        whole.or_else(first).unwrap_or_else(|| "Who did it?".into())
    }

    /// The sentence with someone who does it.
    pub fn by(&self, who: &str) -> String {
        let who = who.trim();
        let who = as_doer(who, &Word { start: 0, end: 0, text: String::new(), small: String::new(), tag: None, word: true });
        let (v, one, me) = (&self.verb, is_one(&who), who.eq_ignore_ascii_case("i"));
        let not = if v.not { " not" } else { "" };
        let how = if self.how.is_empty() { String::new() } else { format!(" {}", self.how) };
        let does = |yes: &str, no: &str| if one { yes.to_string() } else { no.to_string() };
        let be = |then: bool| match then {
            true if one || me => "was",
            true => "were",
            false if me => "am",
            false if one => "is",
            false => "are",
        };
        let verb = match &v.time {
            Time::Then if v.not => format!("did not{how} {}", v.base),
            Time::Then => format!("{how} {}", v.past),
            Time::Now if v.not => format!("{} not{how} {}", does("does", "do"), v.base),
            Time::Now => format!("{how} {}", if one { with_s(&v.base) } else { v.base.clone() }),
            Time::Going { then } => format!("{}{not}{how} {}", be(*then), with_ing(&v.base, &v.past)),
            Time::Been { then: true } => format!("had{not}{how} {}", v.done),
            Time::Been { then: false } => format!("{}{not}{how} {}", does("has", "have"), v.done),
            Time::May(may) if may == "can" && v.not => format!("cannot{how} {}", v.base),
            Time::May(may) => format!("{may}{not}{how} {}", v.base),
            Time::MayHave(may) => format!("{may}{not} have{how} {}", v.done),
            Time::Must(must) => {
                let must = match *must {
                    "have to" => does("has to", "have to"),
                    "need to" => does("needs to", "need to"),
                    other => other.to_string(),
                };
                format!("{must}{how} {}", v.base)
            }
        };
        let loose = matches!(self.what.as_str(), "it" | "me" | "him" | "her" | "us" | "them" | "you" | "this" | "that") && LOOSE.contains(&v.with.as_str());
        let done = match (v.with.is_empty(), loose) {
            (true, _) => self.what.clone(),
            (_, true) => format!("{} {}", self.what, v.with),
            _ => format!("{} {}", v.with, self.what),
        };
        let first = if self.lead.is_empty() { raised(&who) } else { who };
        let whole = format!("{}{first} {} {}{}", self.lead, verb.trim(), done, self.rest);
        whole.split(' ').filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned(text: &str, who: &str) -> String {
        let p = passive(text, 0).unwrap_or_else(|| panic!("not seen: {text}"));
        p.by(p.who.as_deref().unwrap_or(who))
    }

    #[test]
    fn names_are_found_before_a_place() {
        let near = |text: &str| super::named_before(text, text.chars().count());
        assert_eq!(near("John kicked the ball. "), ["John"]);
        assert_eq!(near("A dog ran in. We saw Anna in London on Monday. "), ["Anna", "the dog"]);
        assert_eq!(near("John came. My sister laughed. John left. "), ["John", "my sister"]);
        assert!(near("It was late. We went home. ").is_empty());
    }

    #[test]
    fn who_did_it_is_there() {
        for (was, to) in [
            ("The cake was eaten by the dog.", "The dog ate the cake."),
            ("The cake was eaten by the dog on Friday.", "The dog ate the cake on Friday."),
            ("I was helped by my teacher.", "My teacher helped me."),
            ("The letter was written by him.", "He wrote the letter."),
            ("The children are looked after by their aunt.", "Their aunt looks after the children."),
            ("Tom is being followed by two cats.", "Two cats are following Tom."),
            ("The game has been stopped by the police.", "The police have stopped the game."),
            ("The room will be cleaned by Anna.", "Anna will clean the room."),
            ("Yesterday, the window was broken by the boys.", "Yesterday, the boys broke the window."),
        ] {
            assert_eq!(turned(was, "-"), to);
        }
    }

    #[test]
    fn who_did_it_is_asked() {
        for (was, who, to) in [
            ("The window was broken.", "the boys", "The boys broke the window."),
            ("The window was broken when we came home.", "the boys", "The boys broke the window when we came home."),
            ("The report must be finished by Friday.", "me", "I must finish the report by Friday."),
            ("The letter was not sent.", "Anna", "Anna did not send the letter."),
            ("The dog isn't fed on Sundays.", "Tom", "Tom does not feed the dog on Sundays."),
            ("The bags were quickly taken away.", "they", "They quickly took away the bags."),
            ("The room needs to be painted.", "we", "We need to paint the room."),
            ("It was decided that we should wait.", "the school", "The school decided that we should wait."),
            ("She was told to wait.", "The teacher", "The teacher told her to wait."),
            ("About 1,200 people were invited.", "we", "We invited about 1,200 people."),
            ("We were made to feel welcome.", "the school", "The school made us feel welcome."),
            ("They could have been seen.", "someone", "Someone could have seen them."),
        ] {
            assert_eq!(turned(was, who), to);
        }
    }

    #[test]
    fn the_rest_is_left_alone() {
        for text in [
            "The dog ate the cake.", "I was tired.", "She is interested in music.", "He was born in May.", "Was the window broken?",
            "The man who was seen by Tom ran away.", "I am used to it.", "They were married by then.", "He has been to Oslo.",
            "The file is attached.", "It was sent on Dec. 11 to Tom.", "It should be noted in passing that he left.", "They were too scared.", "The riots were started by the attack on the city.",
            "The shirt was washed and ironed.", "There was broken glass.", "It is a used car.",
        ] {
            assert_eq!(passive(text, 0), None, "{text}");
        }
    }

    #[test]
    fn by_is_not_always_who() {
        for text in ["The work was done by hand.", "It will be sent by Friday.", "The bags were left by the door.", "The price was cut by 20 pounds."] {
            assert_eq!(passive(text, 0).and_then(|p| p.who), None, "{text}");
        }
    }

    #[test]
    fn the_sentence_that_holds_the_place() {
        let text = "I like it. The window was broken. We left.";
        assert_eq!(passive(text, 3), None);
        let p = passive(text, 15).unwrap();
        assert_eq!(text[p.start..p.end], *"The window was broken.");
        assert_eq!(passive(text, 36), None);
    }

    #[test]
    fn it_asks_in_the_words_of_the_sentence() {
        for (text, asks) in [
            ("The window was broken.", "Who broke the window?"),
            ("In June, the houses were not counted.", "Who did not count the houses?"),
            ("The report must be finished by Friday.", "Who must finish the report by Friday?"),
            ("Two men have been killed.", "Who has killed two men?"),
            ("The room is being painted.", "Who is painting the room?"),
            ("The two letters were sent in connection with the case that began in the old town last week.", "Who sent the two letters?"),
            ("He was given permission to go home early on the last day before the long holiday.", "Who did it?"),
        ] {
            assert_eq!(passive(text, 0).map(|p| p.asks()).as_deref(), Some(asks), "{text}");
        }
    }
}
