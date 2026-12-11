#[test]
fn test_drain_sum() {
    assert_eq!(drain_sum(vec![1, 2, 3]), 6);
    assert_eq!(drain_sum(vec![]), 0);
    assert_eq!(drain_sum(vec![5]), 5);
}

#[test]
fn test_count_items() {
    assert_eq!(count_items(vec![10, 20, 30]), 3);
    assert_eq!(count_items(vec![]), 0);
}
