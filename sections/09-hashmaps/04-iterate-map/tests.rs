#[test]
fn test_sums_all_values() {
    let mut map = std::collections::HashMap::new();
    map.insert("a".to_string(), 1);
    map.insert("b".to_string(), 2);
    map.insert("c".to_string(), 3);
    assert_eq!(sum_values(&map), 6);
}

#[test]
fn test_empty_map_sums_to_zero() {
    let map: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
    assert_eq!(sum_values(&map), 0);
}

#[test]
fn test_single_entry() {
    let mut map = std::collections::HashMap::new();
    map.insert("only".to_string(), 42);
    assert_eq!(sum_values(&map), 42);
}
