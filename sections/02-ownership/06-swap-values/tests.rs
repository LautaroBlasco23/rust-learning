#[test]
fn test_swap_pair() {
    let (a, b) = swap_pair(String::from("left"), String::from("right"));
    assert_eq!(a, "right");
    assert_eq!(b, "left");
}

#[test]
fn test_swap_ints() {
    assert_eq!(swap_ints(1, 2), (2, 1));
}
