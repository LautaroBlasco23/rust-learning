#[test]
fn test_fibonacci_memo_base_cases() {
    assert_eq!(fibonacci_memo(0), 0);
    assert_eq!(fibonacci_memo(1), 1);
}

#[test]
fn test_fibonacci_memo_medium() {
    assert_eq!(fibonacci_memo(10), 55);
    assert_eq!(fibonacci_memo(20), 6765);
}

#[test]
fn test_fibonacci_memo_large_is_fast() {
    assert_eq!(fibonacci_memo(30), 832_040);
}
