#[test]
fn test_reverse_positive() {
    assert_eq!(reverse_number(123), 321);
    assert_eq!(reverse_number(7), 7);
}

#[test]
fn test_reverse_negative() {
    assert_eq!(reverse_number(-123), -321);
}

#[test]
fn test_reverse_trailing_zeros_and_zero() {
    assert_eq!(reverse_number(100), 1);
    assert_eq!(reverse_number(0), 0);
    assert_eq!(reverse_number(1200), 21);
}
