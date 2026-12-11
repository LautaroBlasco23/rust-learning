#[test]
fn test_pair_of_integers() {
    let pair = Pair::new(1, 2);
    assert_eq!(*pair.first(), 1);
    assert_eq!(*pair.second(), 2);
}

#[test]
fn test_pair_of_strings() {
    let pair = Pair::new("left".to_string(), "right".to_string());
    assert_eq!(pair.first(), "left");
    assert_eq!(pair.second(), "right");
}

#[test]
fn test_pair_of_chars() {
    let pair = Pair::new('x', 'y');
    assert_eq!(*pair.first(), 'x');
    assert_eq!(*pair.second(), 'y');
}
