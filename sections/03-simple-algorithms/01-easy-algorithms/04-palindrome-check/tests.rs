#[test]
fn test_palindrome_true_cases() {
    assert!(is_palindrome("racecar"));
    assert!(is_palindrome("abba"));
    assert!(is_palindrome("Racecar"));
}

#[test]
fn test_palindrome_false_case() {
    assert!(!is_palindrome("hello"));
    assert!(!is_palindrome("ab"));
}

#[test]
fn test_palindrome_empty_and_single() {
    assert!(is_palindrome(""));
    assert!(is_palindrome("x"));
}
