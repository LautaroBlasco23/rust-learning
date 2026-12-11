#[test]
fn test_coin_change_basic() {
    assert_eq!(coin_change(&[1, 2, 5], 11), Some(3));
    assert_eq!(coin_change(&[1, 5, 10, 25], 30), Some(2));
}

#[test]
fn test_coin_change_zero_amount() {
    assert_eq!(coin_change(&[1, 5, 10], 0), Some(0));
}

#[test]
fn test_coin_change_impossible() {
    assert_eq!(coin_change(&[2], 3), None);
    assert_eq!(coin_change(&[], 5), None);
}
