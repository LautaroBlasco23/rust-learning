#[test]
fn test_first_even_found() {
    assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
}

#[test]
fn test_first_even_missing() {
    assert_eq!(first_even(&[1, 3]), None);
    assert_eq!(first_even(&[]), None);
}

#[test]
fn test_has_negative() {
    assert!(has_negative(&[1, -2, 3]));
    assert!(!has_negative(&[1, 2, 3]));
    assert!(!has_negative(&[]));
}

#[test]
fn test_all_positive() {
    assert!(all_positive(&[1, 2, 3]));
    assert!(!all_positive(&[1, 0, 3]));
    assert!(all_positive(&[]));
}
