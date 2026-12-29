//! Reads a sentence a line, and says what can be turned round: `cargo run --example voice < sentences`.
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        match engine::voice::passive(&line, 0) {
            Some(p) => println!("{}\t{}\t{}", p.who.as_deref().unwrap_or("?"), p.by(p.who.as_deref().unwrap_or("SOMEONE")), p.asks()),
            None => println!("-"),
        }
    }
}
