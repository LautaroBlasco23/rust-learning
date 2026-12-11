#[test]
fn test_counts_repeated_words() {
    let mut expected = std::collections::HashMap::new();
    expected.insert("a".to_string(), 2);
    expected.insert("b".to_string(), 1);
    assert_eq!(count_words(&["a", "b", "a"]), expected);
}

#[test]
fn test_counts_empty_input() {
    let expected: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    assert_eq!(count_words(&[]), expected);
}

#[test]
fn test_counts_all_distinct_words() {
    let result = count_words(&["x", "y", "z"]);
    assert_eq!(result.len(), 3);
    assert_eq!(result.get("y").copied(), Some(1));
}
