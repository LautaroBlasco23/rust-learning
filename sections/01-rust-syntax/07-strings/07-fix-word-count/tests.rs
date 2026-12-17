#[test]
fn counts_words() {
    assert_eq!(word_count("hello world"), 2);
    assert_eq!(word_count(""), 0);
}

#[cfg(hidden)]
#[test]
fn handles_extra_whitespace() {
    assert_eq!(word_count("  a   b  "), 2);
    assert_eq!(word_count("one\ntwo\tthree"), 3);
    assert_eq!(word_count("   "), 0);
}
