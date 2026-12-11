#[test]
fn test_parse_number_ok() {
    assert_eq!(parse_number("42"), Ok(42));
}

#[test]
fn test_parse_number_trims_input() {
    assert_eq!(parse_number("  8 "), Ok(8));
}

#[test]
fn test_parse_number_invalid() {
    assert_eq!(parse_number("abc"), Err(CalcError::ParseFailed));
    assert_eq!(parse_number("12x"), Err(CalcError::ParseFailed));
}
