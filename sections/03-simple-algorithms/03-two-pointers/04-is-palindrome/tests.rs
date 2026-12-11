#[test]
fn test_is_palindrome_true_cases() {
    assert!(is_palindrome(&['r', 'a', 'c', 'e', 'c', 'a', 'r']));
    assert!(is_palindrome(&['a', 'b', 'a']));
    assert!(is_palindrome(&['a', 'b', 'b', 'a']));
}

#[test]
fn test_is_palindrome_false_cases() {
    assert!(!is_palindrome(&['h', 'i']));
    assert!(!is_palindrome(&['a', 'b', 'c']));
    assert!(!is_palindrome(&['r', 'a', 'c', 'e', 'c', 'a', 'x']));
}

#[test]
fn test_is_palindrome_empty_single_two() {
    assert!(is_palindrome(&[]));
    assert!(is_palindrome(&['x']));
    assert!(is_palindrome(&['x', 'x']));
}
