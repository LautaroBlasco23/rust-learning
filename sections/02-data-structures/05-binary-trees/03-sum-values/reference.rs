struct TreeNode {
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

fn sum_values(root: &Option<Box<TreeNode>>) -> i32 {
    match root {
        None => 0,
        Some(node) => node.value + sum_values(&node.left) + sum_values(&node.right),
    }
}
