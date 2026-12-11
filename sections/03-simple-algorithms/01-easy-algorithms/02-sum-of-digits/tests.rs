#[test]
fn test_sum_of_digits_typical() {
    assert_eq!(sum_of_digits(1234), 10);
    assert_eq!(sum_of_digits(999), 27);
}

#[test]
fn test_sum_of_digits_zero() {
    assert_eq!(sum_of_digits(0), 0);
}

#[test]
fn test_sum_of_digits_single_digit() {
    assert_eq!(sum_of_digits(7), 7);
    assert_eq!(sum_of_digits(1001), 2);
}
