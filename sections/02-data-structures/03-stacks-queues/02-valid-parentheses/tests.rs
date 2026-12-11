#[test]
fn test_simple_pairs() {
    assert!(is_valid("()"));
    assert!(is_valid("[]"));
    assert!(is_valid("{}"));
}

#[test]
fn test_nested_and_sequential() {
    assert!(is_valid("()[]{}"));
    assert!(is_valid("{[]}"));
    assert!(is_valid(""));
}

#[test]
fn test_mismatched_pairs() {
    assert!(!is_valid("(]"));
    assert!(!is_valid("([)]"));
    assert!(!is_valid("{"));
    assert!(!is_valid("}"));
    assert!(!is_valid("(()"));
}
