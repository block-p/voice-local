// Quantized feed-forward block-style classifier. Same feature extraction is
// used by build.rs for training and by notes.rs in the browser. The eleven
// output classes match STYLE_KINDS in notes.rs, in that exact order.
pub const N: usize = 16384;
pub const H: usize = 32;
pub const C: usize = 11;

pub fn features(words: &[String]) -> Vec<usize> {
    let mut ids = vec![0usize];
    let mut add = |seed: u32, s: &str| {
        let h = s
            .bytes()
            .fold(seed, |h, b| (h ^ b as u32).wrapping_mul(16777619));
        ids.push(1 + h as usize % (N - 1));
    };
    let n = words.len();
    for (i, w) in words.iter().take(30).enumerate() {
        if w.is_empty() {
            continue;
        }
        add(13, w);
        if i == 0 {
            add(17, w);
            add(37, w);
        }
        if i + 1 == n {
            add(19, w);
        }
        if i < 6 && i + 1 < n {
            add(29, &format!("{} {}", w, words[i + 1]));
        }
        let chars: Vec<char> = w.chars().collect();
        if chars.len() >= 3 {
            let pre: String = chars[..3].iter().collect();
            let suf: String = chars[chars.len() - 3..].iter().collect();
            add(41, &pre);
            add(43, &suf);
        }
    }
    add(31, &n.min(12).to_string());
    if n >= 2 {
        add(47, &format!("{} {}", words[0], words[1]));
    }
    ids.sort_unstable();
    ids.dedup();
    ids
}

#[allow(dead_code)]
pub fn predict(weights: &[u8], words: &[String]) -> (usize, f32) {
    let ids = features(words);
    let mut h = [0f32; H];
    let scale = 1. / (64. * (ids.len() as f32).sqrt());
    for i in ids {
        for (v, w) in h.iter_mut().zip(&weights[i * H..i * H + H]) {
            *v += *w as i8 as f32 * scale;
        }
    }
    let mut scores = [0f32; C];
    for (x, row) in h.into_iter().zip(weights[N * H..].chunks_exact(C)) {
        let x = x.tanh();
        for (s, w) in scores.iter_mut().zip(row) {
            *s += x * (*w as i8 as f32) / 32.;
        }
    }
    let best = (0..C)
        .max_by(|&a, &b| scores[a].total_cmp(&scores[b]))
        .unwrap();
    (
        best,
        1. / scores.iter().map(|s| (s - scores[best]).exp()).sum::<f32>(),
    )
}
