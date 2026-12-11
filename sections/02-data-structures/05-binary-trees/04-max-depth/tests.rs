#[test]
fn test_depth_empty_and_single() {
    assert_eq!(max_depth(&None), 0);
    assert_eq!(max_depth(&test_leaf(1)), 1);
}

#[test]
fn test_depth_balanced() {
    let tree = test_node(2, test_leaf(1), test_leaf(3));
    assert_eq!(tree.as_ref().unwrap().value, 2);
    assert_eq!(max_depth(&tree), 2);
}

#[test]
fn test_depth_unbalanced() {
    let tree = test_node(1, None, test_node(2, None, test_leaf(3)));
    assert_eq!(max_depth(&tree), 3);
    let bushy = test_node(1, test_node(2, test_leaf(4), None), test_leaf(3));
    assert_eq!(max_depth(&bushy), 3);
}

fn test_node(value: i32, left: Option<Box<TreeNode>>, right: Option<Box<TreeNode>>) -> Option<Box<TreeNode>> {
    Some(Box::new(TreeNode { value, left, right }))
}

fn test_leaf(value: i32) -> Option<Box<TreeNode>> {
    test_node(value, None, None)
}
