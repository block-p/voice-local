#![allow(dead_code)]
#[path = "../features.rs"]
mod features;
#[path = "../notes.rs"]
mod notes;
use std::io::BufRead;
fn main() {
    for s in std::io::stdin().lock().lines() {
        let s = s.unwrap();
        let mut n = notes::Notes::default();
        n.rebuild(&s);
        println!("{}", n.markdown(&s).replace('\n', "|"));
    }
}
