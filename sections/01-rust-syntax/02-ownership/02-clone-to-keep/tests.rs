#[test]
fn test_duplicate_pair() {
    let (first, second) = duplicate_pair(String::from("hi"));
    assert_eq!(first, "hi");
    assert_eq!(second, "hi");
}
