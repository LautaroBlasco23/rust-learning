struct TreeNode {
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

fn sample_tree() -> Option<Box<TreeNode>> {
    Some(Box::new(TreeNode {
        value: 2,
        left: Some(Box::new(TreeNode {
            value: 1,
            left: None,
            right: None,
        })),
        right: Some(Box::new(TreeNode {
            value: 3,
            left: None,
            right: None,
        })),
    }))
}
