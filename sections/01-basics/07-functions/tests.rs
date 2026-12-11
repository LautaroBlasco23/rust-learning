#[test]
fn test_absolute_negative() {
    assert_eq!(absolute(-7), 7);
    assert_eq!(absolute(-1), 1);
}

#[test]
fn test_absolute_non_negative() {
    assert_eq!(absolute(3), 3);
    assert_eq!(absolute(0), 0);
}
