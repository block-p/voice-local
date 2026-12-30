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
