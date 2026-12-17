#[test]
fn distinguishes_empty_from_invalid() {
    assert_eq!(parse_positive(""), Err(ParseError::Empty));
    assert_eq!(parse_positive("abc"), Err(ParseError::NotANumber));
    assert_eq!(parse_positive("42"), Ok(42));
}

#[cfg(hidden)]
#[test]
fn rejects_negative_numbers() {
    assert_eq!(parse_positive("-7"), Err(ParseError::NotANumber));
    assert_eq!(parse_positive("0"), Ok(0));
}
