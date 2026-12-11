#[test]
fn test_middle_of_three() {
    assert_eq!(middle_of_three((1, 2, 3)), 2);
    assert_eq!(middle_of_three((10, 20, 30)), 20);
    assert_eq!(middle_of_three((-5, 0, 5)), 0);
}
