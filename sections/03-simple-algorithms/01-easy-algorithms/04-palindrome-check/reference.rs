pub fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s.to_lowercase().chars().collect();
    chars.iter().eq(chars.iter().rev())
}
