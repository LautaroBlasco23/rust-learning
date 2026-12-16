## A recursive tree type

Each node holds a value and up to two children, each optional and boxed. `Option<Box<TreeNode>>` gives each child its own heap allocation and a natural `None` for a missing child.

```rust
struct TreeNode {
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}
```

## Recursive functions on trees

Almost every tree algorithm mirrors the structure: handle `None` as a base case, then recurse on `left` and `right` of `Some(node)`. Pass `&Option<Box<TreeNode>>` to read the tree without taking ownership; use `as_deref()` to get `Option<&TreeNode>`.

```rust
fn count_nodes(root: &Option<Box<TreeNode>>) -> usize {
    match root {
        None => 0,
        Some(node) => 1 + count_nodes(&node.left) + count_nodes(&node.right),
    }
}
```

## Aggregates and height

Summing folds the value with both recursive results. Height is `1 + max(height(left), height(right))`, with `None` returning `0`. `std::cmp::max` keeps the expression clear.

```rust
fn max_depth(root: &Option<Box<TreeNode>>) -> usize {
    match root {
        None => 0,
        Some(node) => 1 + max_depth(&node.left).max(max_depth(&node.right)),
    }
}
```

## In-order traversal

In-order means left subtree, node, right subtree. Push values into a shared `Vec<&i32>` or `Vec<i32>` as you visit; `root.as_deref()` avoids writing nested matches.

```rust
fn inorder(root: &Option<Box<TreeNode>>, out: &mut Vec<i32>) {
    if let Some(node) = root.as_deref() {
        inorder(&node.left, out);
        out.push(node.value);
        inorder(&node.right, out);
    }
}
```

## Common mistakes

- Storing `TreeNode` by value in its own children without `Box`.
- Forgetting the `None` base case, or returning `0` instead of `1 +` for a node.
- Recursion depth: a very unbalanced tree can overflow the stack, just like a deep linked list.
