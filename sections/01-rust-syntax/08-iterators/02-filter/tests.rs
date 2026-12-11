#[test]
fn test_keeps_only_evens() {
    assert_eq!(evens(&[1, 2, 3, 4]), vec![2, 4]);
}

#[test]
fn test_no_evens_gives_empty() {
    assert_eq!(evens(&[1, 3, 5]), Vec::<i32>::new());
}

#[test]
fn test_empty_input() {
    assert_eq!(evens(&[]), Vec::<i32>::new());
}

#[test]
fn test_negative_evens_and_zero() {
    assert_eq!(evens(&[-4, -3, 0, 2]), vec![-4, 0, 2]);
}
