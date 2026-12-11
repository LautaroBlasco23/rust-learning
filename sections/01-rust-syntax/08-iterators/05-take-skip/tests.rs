#[test]
fn test_skip_then_take() {
    assert_eq!(skip_and_take(&[1, 2, 3, 4, 5], 1, 2), vec![2, 3]);
}

#[test]
fn test_skip_zero_take_all() {
    assert_eq!(skip_and_take(&[1, 2, 3], 0, 10), vec![1, 2, 3]);
}

#[test]
fn test_skip_past_end_is_empty() {
    assert_eq!(skip_and_take(&[1, 2], 5, 3), Vec::<i32>::new());
}

#[test]
fn test_take_zero_is_empty() {
    assert_eq!(skip_and_take(&[1, 2, 3], 0, 0), Vec::<i32>::new());
}
