fn test_sample_map() -> std::collections::HashMap<String, i32> {
    let mut map = std::collections::HashMap::new();
    map.insert("alice".to_string(), 90);
    map.insert("bob".to_string(), 75);
    map
}

#[test]
fn test_present_key_is_found() {
    let map = test_sample_map();
    assert!(has_key(&map, "alice"));
    assert!(has_key(&map, "bob"));
}

#[test]
fn test_missing_key_is_not_found() {
    let map = test_sample_map();
    assert!(!has_key(&map, "mallory"));
}

#[test]
fn test_empty_map_has_no_keys() {
    let map: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
    assert!(!has_key(&map, "alice"));
}
