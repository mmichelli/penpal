//! The checker as a program of its own, beside the window: `penpal-checker <folder>`. Nobody who writes ever waits for it.
//!
//! Every message, both ways, is its length on a line of its own and then the text. They are the messages of the web
//! page's worker (see site/worker.js): in come `names`, `rules` and `all`, and out go `help` and `found`.
use engine::Engine;
use erle_tidy::typing::Fix;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

/// How many pieces of words the model reads at once: the same as on the web page.
const AT_ONCE: usize = 96;

enum Ask {
    Names(String),
    Check { about: String, line: String },
    /// Which sentences could say who did it, and one of them with somebody who did.
    Passive { about: String, line: String },
    Turn { place: usize, who: String, line: String },
    Others(String),
    /// What the model read of a line.
    Read { about: String, line: String, read: Vec<Vec<Fix>> },
}

fn say(what: &str, text: &str) {
    let mut out = io::stdout().lock();
    let _ = write!(out, "{}\n{what}\n{text}", what.len() + 1 + text.len()).and_then(|()| out.flush());
}

fn message(from: &mut impl BufRead) -> Option<String> {
    let mut long = String::new();
    from.read_line(&mut long).ok()?;
    let mut text = vec![0; long.trim().parse().ok()?];
    from.read_exact(&mut text).ok()?;
    String::from_utf8(text).ok()
}

/// The model, on a thread of its own: the rules answer at once, also while it reads.
fn model(folder: &Path, asked: Receiver<(String, String)>, rules: Sender<Ask>) -> Option<()> {
    let file = |name| std::fs::read(folder.join(name)).ok();
    let mut engine = Engine::default();
    engine.open(&file("layers.onnx")?, file("table.bin")?, &file("words.json")?, AT_ONCE).ok()?;
    say("help", "all");
    while let Ok(mut next) = asked.recv() {
        // Only the newest is read: whatever waited has been written over since.
        while let Ok(newer) = asked.try_recv() {
            next = newer;
        }
        let (about, line) = next;
        let read = engine.texts(&line).iter().map(|text| engine.read(text)).collect();
        rules.send(Ask::Read { about, line, read }).ok()?;
    }
    Some(())
}

/// The dictionary and the rules: they answer every question at once, and again when the model has read.
fn rules(folder: &Path, asked: Receiver<Ask>) {
    let mut others = None;
    let mut engine = Engine::default();
    // The dictionary is read the first time something is looked at.
    engine.told("", None);
    say("help", "rules");
    for ask in asked {
        match ask {
            Ask::Names(sheet) => engine.names(&sheet),
            Ask::Passive { about, line } => say("passives", &format!("{about}\n{}", engine.passives(&line))),
            Ask::Turn { place, who, line } => say("turned", &format!("{who}\n{}", engine.turned(&line, place, &who))),
            // The list is read the first time somebody asks for other words.
            Ask::Others(word) => {
                let all = others.get_or_insert_with(|| std::fs::read_to_string(folder.join("others.txt")).unwrap_or_default());
                say("others", &format!("{word}\n{}", if all.is_empty() { "lost" } else { others_for(all, &word) }));
            }
            Ask::Check { about, line } => say("found", &format!("{about}\n{}", engine.told(&line, None))),
            Ask::Read { about, line, read } => say("found", &format!("{about}\n{}", engine.told(&line, Some(read)))),
        }
    }
}

/// What stands after the word in the list of other words, or nothing.
fn others_for<'a>(all: &'a str, word: &str) -> &'a str {
    let key = format!("\n{word}\t");
    all.find(&key).map_or("", |at| all[at + key.len()..].lines().next().unwrap_or_default())
}

fn main() {
    let folder = std::env::args_os().nth(1).unwrap_or_default();
    let lists = folder.clone();
    let (to_rules, for_rules) = channel();
    let (to_model, for_model) = channel();
    let back = to_rules.clone();
    thread::spawn(move || rules(Path::new(&lists), for_rules));
    thread::spawn(move || {
        if model(Path::new(&folder), for_model, back).is_none() {
            say("help", "part");
        }
    });
    let mut from = io::stdin().lock();
    // It ends when the window does.
    while let Some(text) = message(&mut from) {
        let (what, rest) = text.split_once('\n').unwrap_or((&text, ""));
        let (about, line) = rest.split_once('\n').unwrap_or((rest, ""));
        let (about, line) = (about.to_string(), line.to_string());
        let sent = match what {
            "names" => to_rules.send(Ask::Names(rest.to_string())).is_ok(),
            // Without the model nothing more is said, as on the page.
            "all" => {
                let _ = to_model.send((about, line));
                true
            }
            "passive" => to_rules.send(Ask::Passive { about, line }).is_ok(),
            "others" => to_rules.send(Ask::Others(about)).is_ok(),
            "turn" => {
                let (who, line) = line.split_once('\n').unwrap_or((&line, ""));
                to_rules.send(Ask::Turn { place: about.parse().unwrap_or_default(), who: who.into(), line: line.into() }).is_ok()
            }
            _ => to_rules.send(Ask::Check { about, line }).is_ok(),
        };
        if !sent {
            break;
        }
    }
}

#[test]
fn a_word_is_found_in_the_list_as_a_whole() {
    let all = "\nbig\ta|large|x\nbigger\ta|larger|y\n";
    assert_eq!(others_for(all, "big"), "a|large|x");
    assert_eq!(others_for(all, "bigger"), "a|larger|y");
    assert_eq!(others_for(all, "gger"), "");
}
