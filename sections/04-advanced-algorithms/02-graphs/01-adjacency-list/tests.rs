#[test]
fn test_adjacency_list_chain() {
    let graph = build_adjacency_list(3, &[(0, 1), (1, 2)]);
    assert_eq!(graph, vec![vec![1], vec![0, 2], vec![1]]);
}

#[test]
fn test_adjacency_list_no_edges() {
    let graph = build_adjacency_list(2, &[]);
    assert_eq!(graph, vec![Vec::<usize>::new(), Vec::<usize>::new()]);
}

#[test]
fn test_adjacency_list_empty_and_isolated() {
    assert_eq!(build_adjacency_list(0, &[]), Vec::<Vec<usize>>::new());
    let graph = build_adjacency_list(4, &[(0, 3)]);
    assert_eq!(graph, vec![vec![3], vec![], vec![], vec![0]]);
}
