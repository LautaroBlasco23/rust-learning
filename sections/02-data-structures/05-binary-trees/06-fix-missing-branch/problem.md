# Fix the missing branch

`sum_values` should return the sum of every value in a binary tree. The implementation is complete but visits only one child, so values in the other subtree are missing.

## Examples

- A tree with root `2`, left `1`, right `3` sums to `6`
- `None` sums to `0`

## Rust tip

A recursive tree traversal must sum the current value and both the left and right subtrees.
