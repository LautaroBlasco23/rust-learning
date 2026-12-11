#[test]
fn test_to_owned() {
    assert_eq!(to_owned("hi"), "hi");
}

#[test]
fn test_to_str() {
    let owned = String::from("hello");
    assert_eq!(to_str(&owned), "hello");
}

#[test]
fn test_shout() {
    assert_eq!(shout("hey"), "HEY");
    assert_eq!(shout(""), "");
}
