#[test]
fn zeroth_power_is_one() {
    assert_eq!(power(2, 0), 1);
    assert_eq!(power(2, 3), 8);
}

#[cfg(hidden)]
#[test]
fn handles_zero_base_and_one_exp() {
    assert_eq!(power(0, 0), 1);
    assert_eq!(power(0, 3), 0);
    assert_eq!(power(-3, 3), -27);
}
