//! Counts the memory the checker holds, step by step: `cargo run --profile quick --example mem -- <the model's folder>`.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
struct Count;
static NOW: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let n = NOW.fetch_add(l.size(), Relaxed) + l.size();
        MOST.fetch_max(n, Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Relaxed);
        System.dealloc(p, l)
    }
}
#[global_allocator]
static A: Count = Count;
fn say(what: &str) {
    println!("{what}: now {} MB, most {} MB", NOW.load(Relaxed) / 1_000_000, MOST.load(Relaxed) / 1_000_000);
    MOST.store(NOW.load(Relaxed), Relaxed);
}
fn all(e: &mut engine::Engine, text: &str) -> usize {
    let read = e.texts(text).iter().map(|t| e.read(t)).collect();
    e.check(text, Some(read)).len()
}
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let first = std::env::args().nth(2).is_some();
    let read = |n: &str| std::fs::read(format!("{dir}/{n}")).unwrap();
    let text = "Hi how is it gonig today my freind. He is older then me and I could of won.";
    let mut e = engine::Engine::default();
    say("start");
    if !first {
        e.check(text, None);
        say("rules");
    }
    let (l, t, w) = (read("layers.onnx"), read("table.bin"), read("words.json"));
    e.open(&l, t, &w, 256).unwrap();
    drop((l, w));
    say("opened");
    println!("{}", all(&mut e, text));
    say("all");
    println!("{}", all(&mut e, text));
    say("again");
}
