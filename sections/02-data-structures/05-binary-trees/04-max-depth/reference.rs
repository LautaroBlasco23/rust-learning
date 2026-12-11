struct TreeNode {
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

fn max_depth(root: &Option<Box<TreeNode>>) -> usize {
    match root {
        None => 0,
        Some(node) => {
            let left = max_depth(&node.left);
            let right = max_depth(&node.right);
            1 + std::cmp::max(left, right)
        }
    }
}
