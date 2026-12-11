#[test]
fn test_bfs_shortest_path_chain() {
    let graph = vec![vec![1], vec![0, 2], vec![1, 3], vec![2]];
    assert_eq!(bfs_shortest_path(&graph, 0, 3), Some(3));
    assert_eq!(bfs_shortest_path(&graph, 0, 1), Some(1));
}

#[test]
fn test_bfs_shortest_path_same_node() {
    let graph = vec![vec![1], vec![0]];
    assert_eq!(bfs_shortest_path(&graph, 1, 1), Some(0));
}

#[test]
fn test_bfs_shortest_path_unreachable() {
    let graph = vec![vec![1], vec![0], vec![3], vec![2]];
    assert_eq!(bfs_shortest_path(&graph, 0, 3), None);
    assert_eq!(bfs_shortest_path(&graph, 0, 99), None);
}
