#[test]
fn test_build_label() {
    assert_eq!(build_label("apples", 3), "apples: 3!");
    assert_eq!(build_label("pears", 0), "pears: 0!");
}

#[test]
fn test_exclaim() {
    assert_eq!(exclaim("wow"), "wow!!!");
    assert_eq!(exclaim(""), "!!!");
}
