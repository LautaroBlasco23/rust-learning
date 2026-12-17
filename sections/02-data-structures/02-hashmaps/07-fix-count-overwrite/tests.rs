#[test]
fn counts_repeated_characters() {
    let mut expected = std::collections::HashMap::new();
    expected.insert('a', 2);
    expected.insert('b', 1);
    assert_eq!(char_counts("aba"), expected);
}

#[cfg(hidden)]
#[test]
fn handles_unicode_and_empty() {
    assert_eq!(char_counts(""), std::collections::HashMap::new());
    let counts = char_counts("éé");
    assert_eq!(counts.get(&'é'), Some(&2));
}
