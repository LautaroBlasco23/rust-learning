#[test]
fn test_factorial_zero_and_one() {
    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(1), 1);
}

#[test]
fn test_factorial_small_values() {
    assert_eq!(factorial(5), 120);
    assert_eq!(factorial(6), 720);
}

#[test]
fn test_factorial_ten() {
    assert_eq!(factorial(10), 3_628_800);
}
