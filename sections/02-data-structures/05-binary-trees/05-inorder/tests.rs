#[test]
fn test_inorder_empty_and_single() {
    assert_eq!(inorder(&None), Vec::<i32>::new());
    assert_eq!(inorder(&test_leaf(4)), vec![4]);
}

#[test]
fn test_inorder_balanced() {
    let tree = test_node(2, test_leaf(1), test_leaf(3));
    assert_eq!(inorder(&tree), vec![1, 2, 3]);
}

#[test]
fn test_inorder_unbalanced() {
    let tree = test_node(3, test_node(1, None, test_leaf(2)), test_leaf(4));
    assert_eq!(inorder(&tree), vec![1, 2, 3, 4]);
}

fn test_node(value: i32, left: Option<Box<TreeNode>>, right: Option<Box<TreeNode>>) -> Option<Box<TreeNode>> {
    Some(Box::new(TreeNode { value, left, right }))
}

fn test_leaf(value: i32) -> Option<Box<TreeNode>> {
    test_node(value, None, None)
}
