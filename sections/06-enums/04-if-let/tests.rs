#[test]
fn test_greeting_text() {
    assert_eq!(greeting(&Message::Text("hi".to_string())), "hello, hi!");
}

#[test]
fn test_greeting_quit() {
    assert_eq!(greeting(&Message::Quit), "bye");
}
