// Shared between the build-time trainer and the browser. Keep original text
// untouched: normalization applies only to features and spoken commands.
pub fn norm(s: &str) -> String {
    s.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
        .replace('ي', "ی")
        .replace('ك', "ک")
        .replace(['\u{200c}', '\u{0640}'], "")
        .replace('’', "'")
}

pub fn extract(words: &[String]) -> Vec<String> {
    let mut f = vec!["bias".into()];
    for (i, w) in words.iter().take(24).enumerate() {
        if w.is_empty() {
            continue;
        }
        f.push(format!("w:{w}"));
        if i == 0 {
            f.push(format!("first:{w}"));
        }
        if i < 5 && i + 1 < words.len() {
            f.push(format!("pair:{w}:{}", words[i + 1]));
        }
    }
    if let Some(last) = words.last() {
        f.push(format!("end:{last}"));
    }
    if words.len() > 7 {
        f.push("long".into());
    }
    f.sort_unstable();
    f.dedup();
    f
}
