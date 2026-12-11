#[test]
fn test_degree_of_hub() {
    let graph = vec![vec![1, 2], vec![0], vec![0]];
    assert_eq!(degree(&graph, 0), 2);
    assert_eq!(degree(&graph, 1), 1);
}

#[test]
fn test_degree_isolated_node() {
    let graph = vec![vec![1], vec![0], vec![]];
    assert_eq!(degree(&graph, 2), 0);
}

#[test]
fn test_degree_out_of_bounds() {
    let graph = vec![vec![1], vec![0]];
    assert_eq!(degree(&graph, 9), 0);
    assert_eq!(degree(&Vec::new(), 0), 0);
}
