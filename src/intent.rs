// Quantized feed-forward phrase classifier. Identical feature extraction at training and inference.
pub const N: usize = 32768;
pub const H: usize = 24;
pub const C: usize = 5;
pub fn features(words: &[String]) -> Vec<usize> {
    let mut ids = vec![0];
    let mut add = |seed: u32, s: &str| {
        let h = s
            .bytes()
            .fold(seed, |h, b| (h ^ b as u32).wrapping_mul(16777619));
        ids.push(1 + h as usize % (N - 1));
    };
    for (i, w) in words.iter().take(40).enumerate() {
        if w.is_empty() {
            continue;
        }
        add(13, w);
        if i == 0 {
            add(17, w)
        }
        if i + 1 == words.len() {
            add(19, w)
        }
        if let Some((j, _)) = w.char_indices().rev().nth(2) {
            add(23, &w[j..]);
        }
        if i > 0 {
            add(29, &format!("{} {}", words[i - 1], w));
        }
    }
    add(31, &words.len().min(9).to_string());
    ids
}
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
