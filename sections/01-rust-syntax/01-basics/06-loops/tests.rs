#[test]
fn test_loop_until() {
    assert_eq!(loop_until(4), 4);
    assert_eq!(loop_until(1), 1);
}

#[test]
fn test_sum_while() {
    assert_eq!(sum_while(4), 10);
    assert_eq!(sum_while(0), 0);
}

#[test]
fn test_sum_range() {
    assert_eq!(sum_range(5), 15);
    assert_eq!(sum_range(1), 1);
}
