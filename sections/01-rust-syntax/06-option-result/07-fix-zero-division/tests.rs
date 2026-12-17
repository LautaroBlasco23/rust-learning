#[test]
fn returns_none_for_zero_divisor() {
    assert_eq!(checked_div(10, 0), None);
    assert_eq!(checked_div(10, 2), Some(5));
}

#[cfg(hidden)]
#[test]
fn handles_negative_and_zero_numerator() {
    assert_eq!(checked_div(0, 0), None);
    assert_eq!(checked_div(-9, 3), Some(-3));
}
