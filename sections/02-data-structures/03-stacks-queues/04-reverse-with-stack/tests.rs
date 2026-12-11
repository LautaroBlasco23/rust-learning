#[test]
fn test_reverses_elements() {
    assert_eq!(reverse_with_stack(&[1, 2, 3]), vec![3, 2, 1]);
}

#[test]
fn test_reverses_empty_and_single() {
    assert_eq!(reverse_with_stack(&[]), Vec::<i32>::new());
    assert_eq!(reverse_with_stack(&[42]), vec![42]);
}

#[test]
fn test_reverses_with_duplicates() {
    assert_eq!(reverse_with_stack(&[1, 2, 2, 3]), vec![3, 2, 2, 1]);
}
