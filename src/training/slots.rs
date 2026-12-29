// Keep only token classes for composing training lists from annotated MASSIVE slots.
#[path = "../context.rs"]
mod context;
#[path = "../features.rs"]
mod tokens;
fn main() {
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for row in data.lines() {
        let mut fields = row.splitn(3, '\t');
        let lang = fields.next().unwrap();
        let tag = fields.next().unwrap();
        if !matches!(tag, "3" | "4") {
            continue;
        }
        let values = fields
            .next()
            .unwrap()
            .split_whitespace()
            .map(|w| context::class(&tokens::norm(w)).to_string())
            .collect::<Vec<_>>();
        if !values.is_empty() {
            println!("{} {} {}", lang, tag, values.join(" "));
        }
    }
}
