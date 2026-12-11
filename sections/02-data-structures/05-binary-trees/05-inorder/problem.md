# In-order traversal

An in-order traversal visits the left subtree, then the node, then the right subtree — on a binary search tree that yields the values in sorted order. Building that sequence recursively means combining three pieces: the left results, this value, and the right results.

Write `inorder` to collect the tree's values in in-order into a `Vec<i32>`.

## Examples

- `inorder(&None)` returns an empty vector
- The tree with root `2` and leaves `1`, `3` yields `vec![1, 2, 3]`

## Rust tip

Recursion returns a `Vec` per subtree, so glue them together: extend with the left vec, `push` this node's value, then extend with the right vec.
