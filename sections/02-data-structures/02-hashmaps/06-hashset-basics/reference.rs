use std::collections::HashSet;

fn add_word(set: &mut HashSet<String>, word: &str) -> bool {
    set.insert(word.to_string())
}

fn has_word(set: &HashSet<String>, word: &str) -> bool {
    set.contains(word)
}
