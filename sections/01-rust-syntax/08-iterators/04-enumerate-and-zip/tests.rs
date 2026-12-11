#[test]
fn test_numbered_labels_items() {
    assert_eq!(numbered(&["a", "b"]), vec!["1: a".to_string(), "2: b".to_string()]);
}

#[test]
fn test_numbered_empty() {
    assert_eq!(numbered(&[]), Vec::<String>::new());
}

#[test]
fn test_pair_names_and_scores() {
    assert_eq!(
        pair_names_scores(&["ana", "luis"], &[90, 75]),
        vec![("ana".to_string(), 90), ("luis".to_string(), 75)]
    );
}

#[test]
fn test_zip_stops_at_shorter_slice() {
    assert_eq!(
        pair_names_scores(&["ana", "luis", "mia"], &[90]),
        vec![("ana".to_string(), 90)]
    );
}
