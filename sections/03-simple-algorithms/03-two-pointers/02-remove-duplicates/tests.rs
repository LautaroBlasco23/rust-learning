#[test]
fn test_remove_duplicates_basic() {
    let mut v = vec![1, 1, 2];
    let n = remove_duplicates(&mut v);
    assert_eq!(n, 2);
    assert_eq!(&v[..n], &[1, 2]);
    let mut v = vec![1, 1, 1, 2, 2, 3];
    let n = remove_duplicates(&mut v);
    assert_eq!(n, 3);
    assert_eq!(&v[..n], &[1, 2, 3]);
}

#[test]
fn test_remove_duplicates_no_duplicates() {
    let mut v = vec![1, 2, 3];
    let n = remove_duplicates(&mut v);
    assert_eq!(n, 3);
    assert_eq!(&v[..n], &[1, 2, 3]);
}

#[test]
fn test_remove_duplicates_empty_and_all_same() {
    let mut v: Vec<i32> = vec![];
    assert_eq!(remove_duplicates(&mut v), 0);
    let mut v = vec![5, 5, 5];
    let n = remove_duplicates(&mut v);
    assert_eq!(n, 1);
    assert_eq!(&v[..n], &[5]);
}
