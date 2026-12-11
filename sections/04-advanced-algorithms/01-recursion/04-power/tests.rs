#[test]
fn test_power_zero_exponent() {
    assert_eq!(power(2, 0), 1);
    assert_eq!(power(99, 0), 1);
}

#[test]
fn test_power_positive_base() {
    assert_eq!(power(2, 10), 1024);
    assert_eq!(power(3, 4), 81);
}

#[test]
fn test_power_negative_base() {
    assert_eq!(power(-2, 3), -8);
    assert_eq!(power(-2, 4), 16);
}
