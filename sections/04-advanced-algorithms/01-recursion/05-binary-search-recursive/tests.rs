#[test]
fn test_binary_search_found() {
    let data = [1, 3, 5, 7, 9];
    assert_eq!(binary_search_recursive(&data, 1), Some(0));
    assert_eq!(binary_search_recursive(&data, 5), Some(2));
    assert_eq!(binary_search_recursive(&data, 9), Some(4));
}

#[test]
fn test_binary_search_not_found() {
    let data = [1, 3, 5, 7, 9];
    assert_eq!(binary_search_recursive(&data, 4), None);
    assert_eq!(binary_search_recursive(&data, 100), None);
}

#[test]
fn test_binary_search_empty_and_single() {
    assert_eq!(binary_search_recursive(&[], 1), None);
    assert_eq!(binary_search_recursive(&[42], 42), Some(0));
    assert_eq!(binary_search_recursive(&[42], 7), None);
}
