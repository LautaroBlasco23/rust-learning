struct TreeNode {
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

fn sum_values(node: &Option<Box<TreeNode>>) -> i32 {
    match node {
        None => 0,
        Some(n) => n.value + sum_values(&n.left) + sum_values(&n.right),
    }
}
