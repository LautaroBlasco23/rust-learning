#[test]
fn test_remove_present_key_returns_value() {
    let mut map = std::collections::HashMap::new();
    map.insert("alice".to_string(), 90);
    assert_eq!(remove_score(&mut map, "alice"), Some(90));
    assert_eq!(map.len(), 0);
}

#[test]
fn test_remove_missing_key_returns_none() {
    let mut map = std::collections::HashMap::new();
    map.insert("bob".to_string(), 75);
    assert_eq!(remove_score(&mut map, "mallory"), None);
    assert_eq!(map.len(), 1);
}

#[test]
fn test_remove_from_empty_map() {
    let mut map: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
    assert_eq!(remove_score(&mut map, "alice"), None);
}
