//! A word a line in, and out come those that the checker calls a spelling mistake, with what it offers.
use std::io::BufRead;

fn main() {
    let mut engine = engine::Engine::default();
    for word in std::io::stdin().lock().lines().map_while(Result::ok) {
        for found in engine.check(&word, None).iter().filter(|f| f.why == "Spelling") {
            println!("{word}\t{}", found.offers.first().cloned().unwrap_or_default());
        }
    }
}
