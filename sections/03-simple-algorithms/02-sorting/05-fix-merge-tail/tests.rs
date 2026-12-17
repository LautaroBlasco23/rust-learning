#[test]
fn merges_sorted_slices() {
    assert_eq!(merge(&[1, 4], &[2, 3, 5]), vec![1, 2, 3, 4, 5]);
    assert_eq!(merge(&[], &[1, 2]), vec![1, 2]);
}

#[cfg(hidden)]
#[test]
fn keeps_remaining_tail() {
    assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
    assert_eq!(merge(&[1, 2, 3], &[0]), vec![0, 1, 2, 3]);
    assert_eq!(merge(&[5], &[1, 2, 3]), vec![1, 2, 3, 5]);
}
