#[test]
fn test_excerpt_holds_borrowed_text() {
    let source = String::from("hello rust");
    let excerpt = Excerpt::new(&source);
    assert_eq!(excerpt.text(), "hello rust");
}

#[test]
fn test_excerpt_from_str_literal() {
    let excerpt = Excerpt::new("some text");
    assert_eq!(excerpt.text(), "some text");
}

#[test]
fn test_excerpt_empty_text() {
    let excerpt = Excerpt::new("");
    assert_eq!(excerpt.text(), "");
}
