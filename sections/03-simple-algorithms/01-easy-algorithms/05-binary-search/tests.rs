#[test]
fn test_binary_search_found_positions() {
    assert_eq!(binary_search(&[1, 3, 5, 7], 5), Some(2));
    assert_eq!(binary_search(&[1, 3, 5, 7], 1), Some(0));
    assert_eq!(binary_search(&[1, 3, 5, 7], 7), Some(3));
}

#[test]
fn test_binary_search_not_found() {
    assert_eq!(binary_search(&[1, 3, 5, 7], 4), None);
    assert_eq!(binary_search(&[1, 3, 5, 7], 99), None);
}

#[test]
fn test_binary_search_empty_slice() {
    assert_eq!(binary_search(&[], 1), None);
    assert_eq!(binary_search(&[42], 42), Some(0));
}
