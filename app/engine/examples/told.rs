//! Lines in, what is found in each line out:  told <folder of the model> < lines
use std::io::BufRead;

fn main() {
    let folder = std::env::args().nth(1).expect("which folder?");
    let read = |name: &str| std::fs::read(format!("{folder}/{name}")).unwrap();
    let mut engine = engine::Engine::default();
    engine.open(&read("layers.onnx"), read("table.bin"), &read("words.json")).unwrap();
    let began = std::time::Instant::now();
    let mut lines = 0;
    for line in std::io::stdin().lock().lines() {
        println!("{}", engine.told(&line.unwrap(), true));
        lines += 1;
    }
    eprintln!("{} ms for {lines} lines", began.elapsed().as_millis());
}
