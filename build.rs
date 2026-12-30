#[path = "src/context.rs"]
mod context;
#[path = "src/train.rs"]
mod train;
#[path = "src/features.rs"]
mod features;
// Train a small, deterministic block-style classifier at build time. Only the
// quantized weights are linked into the browser.
#[path = "src/style.rs"]
mod style;
use style::{C, H, N};
const KINDS: [&str; C] = [
    "body",
    "task",
    "heading",
    "sub",
    "bullet",
    "important",
    "question",
    "quote",
    "code",
    "bold",
    "italic",
];
fn main() {
    println!("cargo:rerun-if-changed=src/context.rs");
    println!("cargo:rerun-if-changed=src/train.rs");
    println!("cargo:rerun-if-changed=src/training/slots.txt");
    train::train();
    println!("cargo:rerun-if-changed=src/features.rs");
    println!("cargo:rerun-if-changed=src/style.rs");
    println!("cargo:rerun-if-changed=src/examples.tsv");
    let mut samples: Vec<(Vec<usize>, usize)> = Vec::new();
    let mut counts = [0usize; C];
    for line in include_str!("src/examples.tsv").lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (kind, values) = line.split_once('\t').unwrap();
        let y = KINDS
            .iter()
            .position(|k| *k == kind)
            .unwrap_or_else(|| panic!("unknown style kind {kind}"));
        for value in values.split('|') {
            let words = value
                .split_whitespace()
                .map(features::norm)
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>();
            if words.is_empty() {
                continue;
            }
            counts[y] += 1;
            samples.push((style::features(&words), y));
        }
    }
    let total = samples.len() as f32;
    let weight: Vec<f32> = counts
        .iter()
        .map(|&n| {
            if n == 0 {
                0.
            } else {
                (total / (C as f32 * n as f32)).clamp(0.35, 3.)
            }
        })
        .collect();
    let mut seed = 2713_u32;
    let mut rnd = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let mut a = vec![[0f32; H]; N];
    let mut b = [[0f32; C]; H];
    for w in a.iter_mut().flatten().chain(b.iter_mut().flatten()) {
        *w = (rnd(2001) as f32 - 1000.) * 0.00006;
    }
    for epoch in 0..22 {
        for i in (1..samples.len()).rev() {
            samples.swap(i, rnd(i + 1));
        }
        let rate = 0.085 / (1. + epoch as f32 * 0.045);
        for (x, y) in &samples {
            let mut h = [0f32; H];
            let mut z = [0f32; C];
            let scale = 1. / (x.len() as f32).sqrt();
            for &k in x {
                for j in 0..H {
                    h[j] += a[k][j] * scale;
                }
            }
            for j in 0..H {
                h[j] = h[j].tanh();
                for k in 0..C {
                    z[k] += h[j] * b[j][k];
                }
            }
            let e = z.map(f32::exp);
            let sum = e.iter().sum::<f32>();
            let lr = rate * weight[*y];
            let dz = std::array::from_fn::<_, C, _>(|k| {
                ((k == *y) as u8 as f32 - e[k] / sum) * lr
            });
            let mut dh = [0f32; H];
            for j in 0..H {
                for k in 0..C {
                    dh[j] += b[j][k] * dz[k];
                    b[j][k] += h[j] * dz[k];
                }
                dh[j] *= scale * (1. - h[j] * h[j]);
            }
            for &k in x {
                for j in 0..H {
                    a[k][j] += dh[j];
                }
            }
        }
    }
    let mut weights = Vec::with_capacity(N * H + H * C);
    weights.extend(a.iter().flatten().map(|v| (v * 64.).round() as i8 as u8));
    weights.extend(b.iter().flatten().map(|v| (v * 32.).round() as i8 as u8));
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("style.bin"),
        &weights,
    )
    .unwrap();
}
