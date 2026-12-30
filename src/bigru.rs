// Two independent GRU directions, reset after the recurrent projection.
// Input rows combine a token embedding, lexical class and preceding punctuation.
pub const H: usize = 40;
pub const G: usize = H * 3;
pub const K: usize = 8;
pub const WORDS: usize = 16384;
pub const V: usize = WORDS + 32;
pub type State = [f32; H];
pub type Row = [f32; G];
pub type Logits = [f32; K];
pub type Ids = [usize; 3];
pub fn ids(word: &str, class: usize, prev: &str) -> Ids {
    let key = word
        .bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    [
        32 + key as usize % WORDS,
        class,
        if prev.ends_with(['.', '!', '؟', '?']) {
            25
        } else if prev.ends_with([',', '،', ':']) {
            26
        } else {
            24
        },
    ]
}
#[derive(Clone, Copy)]
pub struct Step {
    pub h: State,
    pub r: State,
    pub z: State,
    pub n: State,
    pub proj: State,
}
impl Default for Step {
    fn default() -> Self {
        Self {
            h: [0.; H],
            r: [0.; H],
            z: [0.; H],
            n: [0.; H],
            proj: [0.; H],
        }
    }
}
#[inline]
pub fn step(x: Row, rec: &[Row; H], prev: State) -> Step {
    let mut u = [0.; G];
    for j in 0..H {
        for k in 0..G {
            u[k] += prev[j] * rec[j][k];
        }
    }
    let mut s = Step::default();
    for j in 0..H {
        let z = 1. / (1. + (-x[j] - u[j]).exp());
        let r = 1. / (1. + (-x[j + H] - u[j + H]).exp());
        let v = u[j + 2 * H];
        let n = (x[j + 2 * H] + r * v).tanh();
        s.z[j] = z;
        s.r[j] = r;
        s.n[j] = n;
        s.proj[j] = v;
        s.h[j] = z * prev[j] + (1. - z) * n;
    }
    s
}
pub fn softmax(mut y: Logits) -> Logits {
    let max = y.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.;
    for v in &mut y {
        *v = (*v - max).exp();
        sum += *v
    }
    for v in &mut y {
        *v /= sum
    }
    y
}

fn tensor<'a>(data: &mut &'a [u8], n: usize) -> (f32, &'a [u8]) {
    let scale = f32::from_le_bytes(data[..4].try_into().unwrap());
    let (v, rest) = data[4..].split_at(n);
    *data = rest;
    (scale, v)
}
pub fn predict(input: &[Ids]) -> Vec<(usize, f32)> {
    let mut data = include_bytes!("bigru.bin").as_slice();
    let mut logits = vec![[0.; K]; input.len()];
    for rev in [false, true] {
        let (es, em) = tensor(&mut data, V * G);
        let (rs, rm) = tensor(&mut data, H * G);
        let (os, om) = tensor(&mut data, H * K);
        let rec = std::array::from_fn(|j| std::array::from_fn(|k| rm[j * G + k] as i8 as f32 * rs));
        let mut h = [0.; H];
        for t in 0..input.len() {
            let i = if rev { input.len() - 1 - t } else { t };
            let [a, b, c] = input[i];
            let row = std::array::from_fn(|k| {
                (em[a * G + k] as i8 as f32
                    + em[b * G + k] as i8 as f32
                    + em[c * G + k] as i8 as f32)
                    * es
            });
            h = step(row, &rec, h).h;
            for j in 0..H {
                for k in 0..K {
                    logits[i][k] += h[j] * om[j * K + k] as i8 as f32 * os;
                }
            }
        }
    }
    logits
        .into_iter()
        .map(|z| {
            let p = softmax(z);
            let k = (0..K).max_by(|a, b| p[*a].total_cmp(&p[*b])).unwrap();
            (k, p[k])
        })
        .collect()
}
