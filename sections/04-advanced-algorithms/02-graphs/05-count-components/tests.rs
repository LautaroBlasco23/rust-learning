#[test]
fn test_count_components_two_groups() {
    let graph = vec![vec![1], vec![0], vec![3], vec![2]];
    assert_eq!(count_components(&graph), 2);
}

#[test]
fn test_count_components_single_and_isolated() {
    let connected = vec![vec![1], vec![0, 2], vec![1]];
    assert_eq!(count_components(&connected), 1);
    let isolated = vec![vec![], vec![], vec![]];
    assert_eq!(count_components(&isolated), 3);
}

#[test]
fn test_count_components_empty() {
    assert_eq!(count_components(&[]), 0);
}
