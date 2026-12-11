#[test]
fn test_two_sum_sorted_found() {
    assert_eq!(two_sum_sorted(&[1, 2, 4, 7], 6), Some((1, 2)));
    assert_eq!(two_sum_sorted(&[1, 2, 4, 7], 8), Some((0, 3)));
    assert_eq!(two_sum_sorted(&[2, 3, 4], 6), Some((0, 2)));
}

#[test]
fn test_two_sum_sorted_not_found() {
    assert_eq!(two_sum_sorted(&[1, 2, 4, 7], 20), None);
    assert_eq!(two_sum_sorted(&[1, 2, 4, 7], 1), None);
}

#[test]
fn test_two_sum_sorted_short_slices() {
    assert_eq!(two_sum_sorted(&[], 0), None);
    assert_eq!(two_sum_sorted(&[3], 3), None);
    assert_eq!(two_sum_sorted(&[3, 3], 6), Some((0, 1)));
}
