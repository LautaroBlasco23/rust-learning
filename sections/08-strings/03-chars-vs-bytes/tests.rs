#[test]
fn test_char_count() {
    assert_eq!(char_count("hello"), 5);
    assert_eq!(char_count(""), 0);
}

#[test]
fn test_char_count_unicode() {
    // 5 characters, 6 bytes: 'é' takes two bytes in UTF-8.
    assert_eq!(char_count("héllo"), 5);
}

#[test]
fn test_first_char_and_vowels() {
    assert_eq!(first_char("abc"), Some('a'));
    assert_eq!(first_char(""), None);
    assert_eq!(count_vowels("banana"), 3);
    assert_eq!(count_vowels("xyz"), 0);
}
