#[test]
fn returns_none_for_empty_slice() {
    let empty: [i32; 0] = [];
    assert_eq!(largest(&empty), None);
    assert_eq!(largest(&[3, 9, 4]), Some(9));
}

#[cfg(hidden)]
#[test]
fn works_for_other_ordered_types() {
    assert_eq!(largest(&['a', 'z', 'm']), Some('z'));
    assert_eq!(largest(&[1.5, -2.0, 4.25]), Some(4.25));
}
