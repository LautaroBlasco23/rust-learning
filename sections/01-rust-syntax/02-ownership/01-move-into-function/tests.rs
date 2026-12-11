#[test]
fn test_consume_and_len() {
    assert_eq!(consume_and_len(String::from("hello")), 5);
    assert_eq!(consume_and_len(String::from("")), 0);
}
