#[test]
fn test_insert_and_get_returns_value() {
    assert_eq!(insert_and_get(), Some(42));
}

#[test]
fn test_insert_and_get_is_some() {
    assert!(insert_and_get().is_some());
}
