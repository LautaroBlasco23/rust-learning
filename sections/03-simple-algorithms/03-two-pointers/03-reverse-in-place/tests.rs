#[test]
fn test_reverse_in_place_odd_and_even() {
    let mut v = vec![1, 2, 3];
    reverse_in_place(&mut v);
    assert_eq!(v, vec![3, 2, 1]);
    let mut v = vec![1, 2, 3, 4];
    reverse_in_place(&mut v);
    assert_eq!(v, vec![4, 3, 2, 1]);
}

#[test]
fn test_reverse_in_place_empty_and_single() {
    let mut v: Vec<i32> = vec![];
    reverse_in_place(&mut v);
    assert_eq!(v, Vec::<i32>::new());
    let mut v = vec![9];
    reverse_in_place(&mut v);
    assert_eq!(v, vec![9]);
}

#[test]
fn test_reverse_in_place_twice_restores() {
    let mut v = vec![1, 2, 3, 4, 5];
    reverse_in_place(&mut v);
    reverse_in_place(&mut v);
    assert_eq!(v, vec![1, 2, 3, 4, 5]);
}
