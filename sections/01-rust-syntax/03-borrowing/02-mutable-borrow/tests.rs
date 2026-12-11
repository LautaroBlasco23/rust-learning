#[test]
fn test_append_bang() {
    let mut text = String::from("hi");
    append_bang(&mut text);
    assert_eq!(text, "hi!");
}

#[test]
fn test_increment() {
    let mut n = 41;
    increment(&mut n);
    assert_eq!(n, 42);
}
