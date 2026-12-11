#[test]
fn test_max_subarray_classic() {
    assert_eq!(max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
}

#[test]
fn test_max_subarray_all_positive() {
    assert_eq!(max_subarray(&[1, 2, 3]), 6);
    assert_eq!(max_subarray(&[5]), 5);
}

#[test]
fn test_max_subarray_all_negative_and_empty() {
    assert_eq!(max_subarray(&[-5, -1, -3]), -1);
    assert_eq!(max_subarray(&[]), 0);
}
