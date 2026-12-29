#[path = "../intent.rs"]
mod intent;
#[path = "../features.rs"]
mod tokens;
use intent::*;
use std::fs;
fn read(path: &str) -> Vec<(String, usize, Vec<String>)> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|s| {
            let mut col = s.splitn(3, '\t');
            let lang = col.next().unwrap().to_string();
            let label = col.next().unwrap().parse().unwrap();
            (
                lang,
                label,
                col.next()
                    .unwrap()
                    .split_whitespace()
                    .map(tokens::norm)
                    .collect(),
            )
        })
        .collect()
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut seed = 1597_u32;
    let mut rnd = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let mut data: Vec<_> = read(&args[1])
        .into_iter()
        .map(|(_, y, w)| (features(&w), y))
        .collect();
    let mut a = vec![[0f32; H]; N];
    let mut b = [[0f32; C]; H];
    for w in a.iter_mut().flatten().chain(b.iter_mut().flatten()) {
        *w = (rnd(2001) as f32 - 1000.) * 0.00006;
    }
    for epoch in 0..15 {
        for i in (1..data.len()).rev() {
            data.swap(i, rnd(i + 1));
        }
        for (x, y) in &data {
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
            let rate = 0.11 / (1. + epoch as f32 * 0.22) * if *y >= 3 { 2. } else { 1. };
            let dz =
                std::array::from_fn::<_, C, _>(|k| ((k == *y) as u8 as f32 - e[k] / sum) * rate);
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
    let weights: Vec<_> = a
        .iter()
        .flatten()
        .map(|v| (v * 64.).round() as i8 as u8)
        .chain(b.iter().flatten().map(|v| (v * 32.).round() as i8 as u8))
        .collect();
    fs::write(&args[2], &weights).unwrap();
    for path in &args[3..] {
        let rows = read(path);
        for lang in ["en-US", "fa-IR"] {
            let mut matrix = [[0usize; C]; C];
            let mut correct = 0;
            let mut total = 0;
            for (l, y, w) in &rows {
                if l == lang {
                    let (p, _) = predict(&weights, w);
                    matrix[*y][p] += 1;
                    correct += (*y == p) as usize;
                    total += 1;
                }
            }
            println!(
                "{path} {lang} {correct}/{total} {:.2}% {matrix:?}",
                100. * correct as f32 / total as f32
            );
        }
    }
}
