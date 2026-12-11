#[test]
fn test_read_positive_ok() {
    assert_eq!(read_positive("5").unwrap(), 5);
    assert_eq!(read_positive(" 12 ").unwrap(), 12);
    assert_eq!(read_positive("0").unwrap(), 0);
}

#[test]
fn test_read_positive_parse_error() {
    assert!(read_positive("abc").is_err());
}

#[test]
fn test_read_positive_negative_error() {
    assert!(read_positive("-1").is_err());
    assert!(read_positive("-99").is_err());
}
