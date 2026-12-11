#[test]
fn test_borrowed_local() {
    assert_eq!(*borrowed_local(), String::from("hello"));
}
