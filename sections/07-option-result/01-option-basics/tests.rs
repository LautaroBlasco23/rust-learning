#[test]
fn test_find_first_even() {
    assert_eq!(find_first_even(&[1, 3, 4, 6]), Some(4));
    assert_eq!(find_first_even(&[2, 3]), Some(2));
}

#[test]
fn test_find_first_even_none() {
    assert_eq!(find_first_even(&[1, 3, 5]), None);
    assert_eq!(find_first_even(&[]), None);
}

#[test]
fn test_head() {
    assert_eq!(head(&[9, 8]), Some(9));
    assert_eq!(head(&[]), None);
}
