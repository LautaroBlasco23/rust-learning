fn node(
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
) -> Option<Box<TreeNode>> {
    Some(Box::new(TreeNode { value, left, right }))
}

#[test]
fn sums_both_children() {
    let tree = node(2, node(1, None, None), node(3, None, None));
    assert_eq!(sum_values(&tree), 6);
}

#[cfg(hidden)]
#[test]
fn handles_empty_and_deep_right() {
    assert_eq!(sum_values(&None), 0);
    let tree = node(1, None, node(2, None, node(3, None, None)));
    assert_eq!(sum_values(&tree), 6);
}
