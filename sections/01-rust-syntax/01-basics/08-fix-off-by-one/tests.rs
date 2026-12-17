#[test]
fn sums_inclusive_range() {
    assert_eq!(sum_to(5), 15);
    assert_eq!(sum_to(1), 1);
    assert_eq!(sum_to(0), 0);
}

#[cfg(hidden)]
#[test]
fn larger_values() {
    assert_eq!(sum_to(10), 55);
    assert_eq!(sum_to(100), 5050);
}
