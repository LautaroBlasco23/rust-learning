#[test]
fn test_divide_ok() {
    assert_eq!(divide(10, 2), Ok(5));
    assert_eq!(divide(9, 3), Ok(3));
}

#[test]
fn test_divide_by_zero() {
    assert_eq!(divide(10, 0), Err("cannot divide by zero".to_string()));
}

#[test]
fn test_parse_positive() {
    assert_eq!(parse_positive("3"), Ok(3));
    assert!(parse_positive("-1").is_err());
    assert!(parse_positive("nope").is_err());
    assert!(parse_positive("0").is_err());
}
