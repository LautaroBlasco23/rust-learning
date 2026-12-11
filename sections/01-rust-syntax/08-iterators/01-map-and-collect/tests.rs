#[test]
fn test_doubles_each_element() {
    assert_eq!(doubled(&[1, 2, 3]), vec![2, 4, 6]);
}

#[test]
fn test_doubles_empty_input() {
    assert_eq!(doubled(&[]), Vec::<i32>::new());
}

#[test]
fn test_doubles_zero_and_negatives() {
    assert_eq!(doubled(&[0, -3, 5]), vec![0, -6, 10]);
}
