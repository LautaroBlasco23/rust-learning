#[test]
fn test_max_of_integers() {
    assert_eq!(max_value(3, 7), 7);
    assert_eq!(max_value(9, 2), 9);
}

#[test]
fn test_max_of_floats() {
    assert_eq!(max_value(2.5, 1.5), 2.5);
}

#[test]
fn test_max_of_chars() {
    assert_eq!(max_value('a', 'c'), 'c');
    assert_eq!(max_value('z', 'b'), 'z');
}
