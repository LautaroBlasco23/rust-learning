use std::collections::HashMap;

fn char_counts(text: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for c in text.chars() {
        counts.insert(c, 1);
    }
    counts
}
