#[test]
fn test_sum_inputs_ok() {
    assert_eq!(sum_inputs(&["1", "2", "3"]), Ok(6));
    assert_eq!(sum_inputs(&["10"]), Ok(10));
}

#[test]
fn test_sum_inputs_empty_is_zero() {
    assert_eq!(sum_inputs(&[]), Ok(0));
}

#[test]
fn test_sum_inputs_bad_element() {
    assert_eq!(sum_inputs(&["1", "x", "3"]), Err(AppError::ParseFailed));
}
