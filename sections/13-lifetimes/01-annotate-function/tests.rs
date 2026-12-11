#[test]
fn test_longer_second_string() {
    assert_eq!(longer("hi", "hello"), "hello");
}

#[test]
fn test_longer_first_string() {
    assert_eq!(longer("rust", "go"), "rust");
}

#[test]
fn test_longer_equal_lengths_picks_first() {
    assert_eq!(longer("cat", "dog"), "cat");
}
