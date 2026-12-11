#[test]
fn test_count_vowels_lowercase() {
    assert_eq!(count_vowels("hello"), 2);
    assert_eq!(count_vowels("programming"), 3);
}

#[test]
fn test_count_vowels_uppercase() {
    assert_eq!(count_vowels("AeIoU"), 5);
}

#[test]
fn test_count_vowels_none() {
    assert_eq!(count_vowels("xyz"), 0);
    assert_eq!(count_vowels(""), 0);
}
