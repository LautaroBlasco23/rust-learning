#[test]
fn test_insertion_sort_basic() {
    let mut v = vec![4, 2, 3, 1];
    insertion_sort(&mut v);
    assert_eq!(v, vec![1, 2, 3, 4]);
}

#[test]
fn test_insertion_sort_already_sorted_and_reverse() {
    let mut v = vec![1, 2, 3];
    insertion_sort(&mut v);
    assert_eq!(v, vec![1, 2, 3]);
    let mut v = vec![3, 2, 1];
    insertion_sort(&mut v);
    assert_eq!(v, vec![1, 2, 3]);
}

#[test]
fn test_insertion_sort_empty_single_duplicates() {
    let mut v: Vec<i32> = vec![];
    insertion_sort(&mut v);
    assert_eq!(v, Vec::<i32>::new());
    let mut v = vec![7];
    insertion_sort(&mut v);
    assert_eq!(v, vec![7]);
    let mut v = vec![2, 1, 2, 1];
    insertion_sort(&mut v);
    assert_eq!(v, vec![1, 1, 2, 2]);
}
