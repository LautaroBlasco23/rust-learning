#[test]
fn start_to_itself_is_zero() {
    let graph = vec![vec![1], vec![0, 2], vec![1]];
    assert_eq!(bfs_shortest_path(&graph, 1, 1), Some(0));
    assert_eq!(bfs_shortest_path(&graph, 0, 2), Some(2));
}

#[cfg(hidden)]
#[test]
fn handles_unreachable_and_out_of_range() {
    let graph = vec![vec![1], vec![0], vec![]];
    assert_eq!(bfs_shortest_path(&graph, 0, 2), None);
    assert_eq!(bfs_shortest_path(&graph, 0, 5), None);
    assert_eq!(bfs_shortest_path(&[], 0, 0), None);
}
