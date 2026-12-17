#[test]
fn finds_every_element() {
    let items = [1, 3, 5, 7, 9];
    assert_eq!(binary_search(&items, 1), Some(0));
    assert_eq!(binary_search(&items, 9), Some(4));
    assert_eq!(binary_search(&items, 5), Some(2));
    assert_eq!(binary_search(&[42], 42), Some(0));
}

#[cfg(hidden)]
#[test]
fn returns_none_when_absent() {
    let items = [1, 3, 5, 7, 9];
    assert_eq!(binary_search(&items, 4), None);
    assert_eq!(binary_search(&[], 1), None);
}
