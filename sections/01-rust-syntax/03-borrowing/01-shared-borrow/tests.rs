#[test]
fn test_text_len_borrow_keeps_value() {
    let text = String::from("hello");
    assert_eq!(text_len(&text), 5);
    assert_eq!(text, "hello");
}

#[test]
fn test_starts_with_a() {
    assert!(starts_with_a("apple"));
    assert!(!starts_with_a("banana"));
}
