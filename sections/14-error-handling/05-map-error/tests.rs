#[test]
fn test_parse_age_ok() {
    assert_eq!(parse_age("30"), Ok(30));
    assert_eq!(parse_age("0"), Ok(0));
    assert_eq!(parse_age("150"), Ok(150));
}

#[test]
fn test_parse_age_invalid_number() {
    assert_eq!(parse_age("abc"), Err(AppError::InvalidNumber));
    assert_eq!(parse_age("-5"), Err(AppError::InvalidNumber));
}

#[test]
fn test_parse_age_too_old() {
    assert_eq!(parse_age("151"), Err(AppError::TooOld(151)));
    assert_eq!(parse_age("999"), Err(AppError::TooOld(999)));
}
