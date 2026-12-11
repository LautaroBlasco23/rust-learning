#[test]
fn test_doubled_length() {
    assert_eq!(doubled_length(Some("abc")), Some(6));
    assert_eq!(doubled_length(Some("")), Some(0));
    assert_eq!(doubled_length(None), None);
}

#[test]
fn test_parse_and_double() {
    assert_eq!(parse_and_double(Some("21")), Some(42));
    assert_eq!(parse_and_double(Some("-3")), Some(-6));
}

#[test]
fn test_parse_and_double_none() {
    assert_eq!(parse_and_double(Some("nope")), None);
    assert_eq!(parse_and_double(None), None);
}
