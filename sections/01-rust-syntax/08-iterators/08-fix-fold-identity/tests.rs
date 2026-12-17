#[test]
fn multiplies_all_numbers() {
    assert_eq!(product(&[2, 3, 4]), 24);
    assert_eq!(product(&[5]), 5);
    assert_eq!(product(&[]), 1);
}

#[cfg(hidden)]
#[test]
fn handles_zero_and_negatives() {
    assert_eq!(product(&[2, -3, 4]), -24);
    assert_eq!(product(&[0, 9]), 0);
}
