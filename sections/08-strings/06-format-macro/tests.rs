#[test]
fn test_greet() {
    assert_eq!(greet("Ada", 36), "Hello, Ada! You are 36 years old.");
    assert_eq!(greet("Bob", 0), "Hello, Bob! You are 0 years old.");
}

#[test]
fn test_point_string() {
    assert_eq!(point_string(1, 2), "(1, 2)");
    assert_eq!(point_string(-3, 0), "(-3, 0)");
}
