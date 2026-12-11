# Define a tree

A binary tree node has a value plus *two* children, so it needs the same trick as a linked list — twice. Using `Option<Box<TreeNode>>` for each child keeps the type finite in size, and `None` means "no child on this side".

This tree type uses a struct with two optional children rather than an enum; both are fine, but this shape recurses very cleanly.

Write `sample_tree` to build this tree and return its root:

```text
    2
   / \
  1   3
```

## Examples

- The returned root has `value == 2`, a left child `1`, and a right child `3`
- Both leaves have `left == None` and `right == None`

## Rust tip

`Some(Box::new(TreeNode { ... }))` is how a child field points at another node; `None` means "no child here".
