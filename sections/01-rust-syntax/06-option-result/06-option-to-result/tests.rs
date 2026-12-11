#[test]
fn test_require_name() {
    assert_eq!(require_name(Some("Ada")), Ok("Ada"));
    assert_eq!(require_name(None), Err("name is required".to_string()));
}

#[test]
fn test_transpose_ok() {
    assert_eq!(transpose_first(Some(Ok(3))), Ok(Some(3)));
    assert_eq!(transpose_first(None), Ok(None));
}

#[test]
fn test_transpose_err() {
    assert_eq!(
        transpose_first(Some(Err("boom".to_string()))),
        Err("boom".to_string())
    );
}
