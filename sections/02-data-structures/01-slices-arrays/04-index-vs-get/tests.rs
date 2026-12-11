#[test]
fn test_item_in_bounds() {
    assert_eq!(item_or_minus_one(&[10, 20, 30], 1), 20);
    assert_eq!(item_or_minus_one(&[10, 20, 30], 0), 10);
}

#[test]
fn test_item_out_of_bounds() {
    assert_eq!(item_or_minus_one(&[10, 20, 30], 5), -1);
    assert_eq!(item_or_minus_one(&[], 0), -1);
}
