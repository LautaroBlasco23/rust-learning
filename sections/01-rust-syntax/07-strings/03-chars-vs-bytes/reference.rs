pub fn char_count(s: &str) -> usize {
    s.chars().count()
}

pub fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}

pub fn count_vowels(s: &str) -> usize {
    s.chars()
        .filter(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
        .count()
}
