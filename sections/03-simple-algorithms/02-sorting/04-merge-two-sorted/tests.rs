#[test]
fn test_merge_two_sorted_basic() {
    assert_eq!(merge_two_sorted(&[1, 3, 5], &[2, 4]), vec![1, 2, 3, 4, 5]);
    assert_eq!(merge_two_sorted(&[1, 2], &[3, 4]), vec![1, 2, 3, 4]);
}

#[test]
fn test_merge_two_sorted_duplicates() {
    assert_eq!(merge_two_sorted(&[1, 1, 3], &[1, 2]), vec![1, 1, 1, 2, 3]);
}

#[test]
fn test_merge_two_sorted_empty_side() {
    assert_eq!(merge_two_sorted(&[], &[1]), vec![1]);
    assert_eq!(merge_two_sorted(&[1], &[]), vec![1]);
    assert_eq!(merge_two_sorted(&[], &[]), Vec::<i32>::new());
}
