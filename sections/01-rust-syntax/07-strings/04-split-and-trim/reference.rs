pub fn word_count(s: &str) -> usize {
    s.split_whitespace().count()
}

pub fn first_word(s: &str) -> Option<&str> {
    s.split_whitespace().next()
}

pub fn clean(s: &str) -> String {
    s.trim().to_string()
}
