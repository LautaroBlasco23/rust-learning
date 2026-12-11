#[test]
fn test_choose_second_string() {
    assert_eq!(choose("hi", "hello"), "hello");
}

#[test]
fn test_choose_first_string() {
    assert_eq!(choose("rust", "go"), "rust");
}

#[test]
fn test_choose_equal_lengths_picks_first() {
    assert_eq!(choose("cat", "dog"), "cat");
}
