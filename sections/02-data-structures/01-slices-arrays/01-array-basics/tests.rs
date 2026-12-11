#[test]
fn test_sum_array() {
    assert_eq!(sum_array([1, 2, 3, 4]), 10);
    assert_eq!(sum_array([0, 0, 0, 0]), 0);
}

#[test]
fn test_first_plus_last() {
    assert_eq!(first_plus_last([5, 9, 7]), 12);
}
