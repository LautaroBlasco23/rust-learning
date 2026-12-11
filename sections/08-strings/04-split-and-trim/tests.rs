#[test]
fn test_word_count() {
    assert_eq!(word_count("hello world"), 2);
    assert_eq!(word_count("  a  b c "), 3);
    assert_eq!(word_count(""), 0);
}

#[test]
fn test_first_word() {
    assert_eq!(first_word("hello world"), Some("hello"));
    assert_eq!(first_word("   spaced out"), Some("spaced"));
    assert_eq!(first_word(""), None);
}

#[test]
fn test_clean() {
    assert_eq!(clean("  hi "), "hi");
    assert_eq!(clean("hi"), "hi");
}
