#[test]
fn test_add_new_word_returns_true() {
    let mut set = std::collections::HashSet::new();
    assert!(add_word(&mut set, "rust"));
    assert_eq!(set.len(), 1);
}

#[test]
fn test_add_duplicate_word_returns_false() {
    let mut set = std::collections::HashSet::new();
    add_word(&mut set, "rust");
    assert!(!add_word(&mut set, "rust"));
    assert_eq!(set.len(), 1);
}

#[test]
fn test_has_word_membership() {
    let mut set = std::collections::HashSet::new();
    assert!(!has_word(&set, "rust"));
    add_word(&mut set, "rust");
    assert!(has_word(&set, "rust"));
    assert!(!has_word(&set, "python"));
}
