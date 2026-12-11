#[test]
fn test_sum_slice_empty() {
    assert_eq!(sum_slice(&[]), 0);
}

#[test]
fn test_sum_slice_positive() {
    assert_eq!(sum_slice(&[1, 2, 3, 4]), 10);
}

#[test]
fn test_sum_slice_mixed_and_single() {
    assert_eq!(sum_slice(&[-1, 5, -2]), 2);
    assert_eq!(sum_slice(&[7]), 7);
}
