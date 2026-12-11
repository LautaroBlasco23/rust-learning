#[test]
fn test_parse_positive_ok() {
    assert_eq!(parse_positive("42"), Ok(42));
    assert_eq!(parse_positive(" 7 "), Ok(7));
    assert_eq!(parse_positive("0"), Ok(0));
}

#[test]
fn test_parse_positive_empty() {
    assert_eq!(parse_positive(""), Err(AppError::EmptyInput));
    assert_eq!(parse_positive("   "), Err(AppError::EmptyInput));
}

#[test]
fn test_parse_positive_negative() {
    assert_eq!(parse_positive("-3"), Err(AppError::NegativeValue));
    assert_eq!(parse_positive("-100"), Err(AppError::NegativeValue));
}
