#[test]
fn test_sum_empty_and_single() {
    assert_eq!(sum_values(&None), 0);
    assert_eq!(sum_values(&test_leaf(7)), 7);
}

#[test]
fn test_sum_three_nodes() {
    let tree = test_node(2, test_leaf(1), test_leaf(3));
    assert_eq!(sum_values(&tree), 6);
}

#[test]
fn test_sum_with_negatives() {
    let tree = test_node(10, test_leaf(-4), test_node(5, test_leaf(1), None));
    assert_eq!(sum_values(&tree), 12);
}

fn test_node(value: i32, left: Option<Box<TreeNode>>, right: Option<Box<TreeNode>>) -> Option<Box<TreeNode>> {
    Some(Box::new(TreeNode { value, left, right }))
}

fn test_leaf(value: i32) -> Option<Box<TreeNode>> {
    test_node(value, None, None)
}
