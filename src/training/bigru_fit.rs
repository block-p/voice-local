#[path = "../context.rs"]
mod context;
#[path = "../features.rs"]
mod features;
#[path = "../bigru.rs"]
mod net;
use net::*;
use std::io::{BufRead, Write};
struct Dir {
    emb: Vec<Row>,
    rec: [Row; H],
    out: [Logits; H],
}
impl Dir {
    fn init(rand: &mut impl FnMut(usize) -> usize) -> Self {
        let mut d = Self {
            emb: vec![[0.; G]; V],
            rec: [[0.; G]; H],
            out: [[0.; K]; H],
        };
        for p in d.emb.iter_mut().flatten() {
            *p = (rand(2001) as f32 - 1000.) * 0.000035;
        }
        for p in d.rec.iter_mut().flatten().chain(d.out.iter_mut().flatten()) {
            *p = (rand(2001) as f32 - 1000.) * 0.00022;
        }
        d
    }
    fn forward(&self, rev: bool, x: &[Ids], scores: &mut [Logits], s: &mut [Step]) {
        let mut prev = [0.; H];
        for t in 0..x.len() {
            let i = if rev { x.len() - 1 - t } else { t };
            let [a, b, c] = x[i];
            let mut row = self.emb[a];
            for j in 0..G {
                row[j] += self.emb[b][j] + self.emb[c][j];
            }
            s[i] = step(row, &self.rec, prev);
            prev = s[i].h;
            for j in 0..H {
                for k in 0..K {
                    scores[i][k] += prev[j] * self.out[j][k];
                }
            }
        }
    }
    fn train(&mut self, rev: bool, x: &[Ids], d: &[Logits], s: &[Step], lr: f32) {
        let mut dh = [0.; H];
        let mut dr = [[0.; G]; H];
        let mut dw = [[0.; K]; H];
        for t in 0..x.len() {
            let i = if rev { t } else { x.len() - 1 - t };
            let prev = if t + 1 == x.len() {
                [0.; H]
            } else {
                s[if rev { i + 1 } else { i - 1 }].h
            };
            let st = s[i];
            let mut du = [0.; G];
            let mut dx = [0.; G];
            for j in 0..H {
                for k in 0..K {
                    dh[j] += d[i][k] * self.out[j][k];
                    dw[j][k] += st.h[j] * d[i][k];
                }
                let g = dh[j].clamp(-4., 4.);
                let z = st.z[j];
                let r = st.r[j];
                let n = st.n[j];
                let dn = g * (1. - z) * (1. - n * n);
                du[j] = g * (prev[j] - n) * z * (1. - z);
                du[H + j] = dn * st.proj[j] * r * (1. - r);
                du[2 * H + j] = dn * r;
                dx[j] = du[j];
                dx[H + j] = du[H + j];
                dx[2 * H + j] = dn;
                dh[j] = g * z;
            }
            for j in 0..H {
                let mut sums = [0f32; 8];
                for k in 0..G {
                    dr[j][k] += prev[j] * du[k];
                    sums[k % 8] += du[k] * self.rec[j][k];
                }
                dh[j] += sums.iter().sum::<f32>();
            }
            for id in x[i] {
                let rate = if id >= 32 { lr * 2. } else { lr * 0.45 };
                for k in 0..G {
                    self.emb[id][k] += rate * dx[k];
                }
            }
        }
        for j in 0..H {
            for k in 0..G {
                self.rec[j][k] += lr * 0.35 * dr[j][k].clamp(-3., 3.);
            }
            for k in 0..K {
                self.out[j][k] += lr * 0.4 * dw[j][k].clamp(-3., 3.);
            }
        }
    }
    fn save(&self, f: &mut impl Write) {
        for tensor in [
            self.emb.as_flattened(),
            self.rec.as_flattened(),
            self.out.as_flattened(),
        ] {
            let max = tensor.iter().map(|x| x.abs()).fold(0., f32::max);
            let scale = max / 127.;
            f.write_all(&scale.to_le_bytes()).unwrap();
            let bytes: Vec<_> = tensor
                .iter()
                .map(|x| (x / scale).round() as i8 as u8)
                .collect();
            f.write_all(&bytes).unwrap();
        }
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut seed = 91735u32;
    let mut rnd = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let mut rows = Vec::new();
    for line in std::io::BufReader::new(std::fs::File::open(&args[1]).unwrap()).lines() {
        let line = line.unwrap();
        let (sentence, labels) = line.split_once('\t').unwrap();
        let mut prev = "";
        let x: Vec<_> = sentence
            .split_whitespace()
            .map(|s| {
                let w = features::norm(s);
                let v = ids(&w, context::class(&w), prev);
                prev = s;
                v
            })
            .collect();
        assert_eq!(x.len(), labels.len());
        rows.push((x, labels.as_bytes().to_vec()));
    }
    let mut f = Dir::init(&mut rnd);
    let mut b = Dir::init(&mut rnd);
    let mut scores = Vec::new();
    let mut left = Vec::new();
    let mut right = Vec::new();
    for (epoch, lr) in [0.032, 0.018, 0.009, 0.004].into_iter().enumerate() {
        let mut loss = 0f64;
        let mut count = 0;
        for i in (1..rows.len()).rev() {
            rows.swap(i, rnd(i + 1));
        }
        let mut masked = Vec::new();
        for (orig, y) in &rows {
            // Randomly mask lexical identity, retaining class and punctuation.
            masked.clear();
            for (i, &mut_id) in orig.iter().enumerate() {
                let mut id = mut_id;
                if i > 0
                    && !matches!(id[1], 1 | 3 | 5 | 11 | 13 | 14 | 16)
                    && rnd(100) < if id[1] == 0 { 32 } else { 15 }
                {
                    id[0] = 32 + rnd(net::WORDS);
                    if rnd(100) < 25 {
                        id[1] = 0;
                    }
                }
                masked.push(id);
            }
            let x = &masked;
            scores.clear();
            scores.resize(x.len(), [0.; K]);
            left.resize(x.len(), Step::default());
            right.resize(x.len(), Step::default());
            f.forward(false, x, &mut scores, &mut left);
            b.forward(true, x, &mut scores, &mut right);
            for (z, l) in scores.iter_mut().zip(y) {
                let target = (l - b'0') as usize;
                let p = softmax(*z);
                loss -= p[target].max(1e-12).ln() as f64;
                count += 1;
                for k in 0..K {
                    z[k] = (target == k) as u8 as f32 - p[k];
                }
            }
            f.train(false, x, &scores, &left, lr);
            b.train(true, x, &scores, &right, lr);
        }
        println!(
            "epoch {} sequences {} tokens {} loss {:.5}",
            epoch + 1,
            rows.len(),
            count,
            loss / count as f64
        );
        let mut file = std::fs::File::create(&args[2]).unwrap();
        f.save(&mut file);
        b.save(&mut file);
    }
}
