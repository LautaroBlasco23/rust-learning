# Count the nodes

Counting tree nodes is recursion with two branches: an empty tree has zero nodes, otherwise it is one for the root plus everything in the left and right subtrees. The function borrows the tree, so walking it consumes nothing.

Write `count_nodes` to return how many nodes the tree contains.

## Examples

- `count_nodes(&None)` returns `0`
- A root with two leaf children has `3` nodes

## Rust tip

Match on `root`: `None` is the base case, and `Some(node)` recurses on `&node.left` and `&node.right`.
