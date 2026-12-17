#[test]
fn empty_stack_at_end_is_balanced() {
    assert!(is_balanced("()"));
    assert!(!is_balanced("(("));
    assert!(is_balanced(""));
}

#[cfg(hidden)]
#[test]
fn rejects_mismatched_and_unclosed() {
    assert!(!is_balanced("([)]"));
    assert!(!is_balanced("(()"));
    assert!(is_balanced("{[()]}"));
}
