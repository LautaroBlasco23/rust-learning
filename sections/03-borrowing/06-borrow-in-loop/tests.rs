#[test]
fn test_increment_and_append() {
    let mut items = vec![1, 2, 3];
    let count = increment_and_append(&mut items);
    assert_eq!(count, 3);
    assert_eq!(items, vec![2, 3, 4, 0]);
}
