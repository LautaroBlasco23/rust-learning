#[test]
fn test_parse_and_add_ok() {
    assert_eq!(parse_and_add("2", "3"), Ok(5));
    assert_eq!(parse_and_add("-1", "1"), Ok(0));
}

#[test]
fn test_parse_and_add_err() {
    assert_eq!(parse_and_add("x", "3"), Err("invalid number".to_string()));
    assert_eq!(parse_and_add("2", "y"), Err("invalid number".to_string()));
}

#[test]
fn test_parse_and_double_op() {
    assert_eq!(parse_and_double("21"), Ok(42));
    assert_eq!(parse_and_double("bad"), Err("invalid number".to_string()));
}
