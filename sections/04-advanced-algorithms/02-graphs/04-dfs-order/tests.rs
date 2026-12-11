#[test]
fn test_dfs_order_branching() {
    let graph = vec![vec![1, 2], vec![3], vec![4], vec![], vec![]];
    assert_eq!(dfs_order(&graph, 0), vec![0, 1, 3, 2, 4]);
}

#[test]
fn test_dfs_order_line_and_isolated() {
    let line = vec![vec![1], vec![0, 2], vec![1]];
    assert_eq!(dfs_order(&line, 0), vec![0, 1, 2]);
    let single = vec![vec![], vec![2], vec![]];
    assert_eq!(dfs_order(&single, 0), vec![0]);
}

#[test]
fn test_dfs_order_out_of_bounds() {
    let graph = vec![vec![1], vec![0]];
    assert_eq!(dfs_order(&graph, 7), Vec::<usize>::new());
}
