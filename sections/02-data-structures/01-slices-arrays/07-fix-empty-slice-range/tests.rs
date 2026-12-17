#[test]
fn sums_everything_after_the_first() {
    assert_eq!(sum_rest(&[10, 1, 2, 3]), 6);
    assert_eq!(sum_rest(&[7]), 0);
    assert_eq!(sum_rest(&[]), 0);
}

#[cfg(hidden)]
#[test]
fn handles_negatives() {
    assert_eq!(sum_rest(&[5, -2, -8]), -10);
}
