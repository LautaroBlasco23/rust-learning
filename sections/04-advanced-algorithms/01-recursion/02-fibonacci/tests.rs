#[test]
fn test_fibonacci_base_cases() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
}

#[test]
fn test_fibonacci_small_values() {
    assert_eq!(fibonacci(2), 1);
    assert_eq!(fibonacci(6), 8);
}

#[test]
fn test_fibonacci_ten() {
    assert_eq!(fibonacci(10), 55);
}
