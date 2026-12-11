#[test]
fn test_selection_sort_basic() {
    let mut v = vec![3, 1, 2];
    selection_sort(&mut v);
    assert_eq!(v, vec![1, 2, 3]);
}

#[test]
fn test_selection_sort_reverse_and_duplicates() {
    let mut v = vec![5, 4, 3, 2, 1];
    selection_sort(&mut v);
    assert_eq!(v, vec![1, 2, 3, 4, 5]);
    let mut v = vec![2, 2, 1, 3, 1];
    selection_sort(&mut v);
    assert_eq!(v, vec![1, 1, 2, 2, 3]);
}

#[test]
fn test_selection_sort_empty_and_single() {
    let mut v: Vec<i32> = vec![];
    selection_sort(&mut v);
    assert_eq!(v, Vec::<i32>::new());
    let mut v = vec![9];
    selection_sort(&mut v);
    assert_eq!(v, vec![9]);
}
