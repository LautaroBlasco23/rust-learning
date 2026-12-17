#[test]
fn appends_to_the_original() {
    let mut text = String::from("hello");
    append_world(&mut text);
    assert_eq!(text, "hello world");
}

#[cfg(hidden)]
#[test]
fn appends_to_empty_string() {
    let mut text = String::new();
    append_world(&mut text);
    assert_eq!(text, " world");
}
