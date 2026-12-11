struct TreeNode {
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

fn inorder(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    match root {
        None => Vec::new(),
        Some(node) => {
            let mut values = inorder(&node.left);
            values.push(node.value);
            values.extend(inorder(&node.right));
            values
        }
    }
}
