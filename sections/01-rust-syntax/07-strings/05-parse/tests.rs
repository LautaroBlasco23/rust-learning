#[test]
fn test_parse_i32() {
    assert_eq!(parse_i32("42"), Some(42));
    assert_eq!(parse_i32(" 42 "), Some(42));
    assert_eq!(parse_i32("-5"), Some(-5));
}

#[test]
fn test_parse_i32_none() {
    assert_eq!(parse_i32("4x"), None);
    assert_eq!(parse_i32(""), None);
}

#[test]
fn test_parse_or_default() {
    assert_eq!(parse_or_default("10", 7), 10);
    assert_eq!(parse_or_default("bad", 7), 7);
}
