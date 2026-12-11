#[test]
fn test_to_byte_small_values() {
    assert_eq!(to_byte(42), 42);
    assert_eq!(to_byte(0), 0);
    assert_eq!(to_byte(255), 255);
}
