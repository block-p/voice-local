#[path = "src/context.rs"]
mod context;
#[path = "src/train.rs"]
mod train;
// Train a small, deterministic multiclass logistic regression at build time.
// Only a sorted table of coefficients is linked into the browser.
#[path = "src/features.rs"]
mod features;
use std::{collections::BTreeMap, fmt::Write};
fn main() {
    println!("cargo:rerun-if-changed=src/context.rs");
    println!("cargo:rerun-if-changed=src/train.rs");
    println!("cargo:rerun-if-changed=src/training/slots.txt");
    train::train();
    println!("cargo:rerun-if-changed=src/features.rs");
    println!("cargo:rerun-if-changed=src/examples.tsv");
    let mut weights = BTreeMap::<String, [f64; 5]>::new();
    let mut samples = Vec::new();
    for line in include_str!("src/examples.tsv")
        .lines()
        .filter(|l| !l.is_empty())
    {
        let (kind, values) = line.split_once('\t').unwrap();
        let y = ["body", "task", "heading", "bullet", "important"]
            .iter()
            .position(|k| *k == kind)
            .unwrap();
        for value in values.split('|') {
            let x = features::extract(
                &value
                    .split_whitespace()
                    .map(features::norm)
                    .collect::<Vec<_>>(),
            );
            for key in &x {
                weights.entry(key.clone()).or_default();
            }
            samples.push((x, y));
        }
    }
    let mut seed = 17_u32;
    for epoch in 0..90 {
        for i in (1..samples.len()).rev() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            samples.swap(i, seed as usize % (i + 1));
        }
        let lr = 0.19 / (1. + epoch as f64 * 0.04);
        for (x, y) in &samples {
            let mut score = [0_f64; 5];
            for key in x {
                for (s, w) in score.iter_mut().zip(weights[key]) {
                    *s += w;
                }
            }
            let exp = score.map(f64::exp);
            let sum = exp.iter().sum::<f64>();
            for key in x {
                for (i, w) in weights.get_mut(key).unwrap().iter_mut().enumerate() {
                    *w += lr * ((i == *y) as u8 as f64 - exp[i] / sum - 0.002 * *w);
                }
            }
        }
    }
    let mut table = String::from("static WEIGHTS:&[(&str,[i16;5])]=&[\n");
    for (key, w) in weights {
        writeln!(
            table,
            "({key:?},{:?}),",
            w.map(|v| (v * 1024.).round() as i16)
        )
        .unwrap();
    }
    table.push_str("];");
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("weights.rs"),
        table,
    )
    .unwrap();
}
