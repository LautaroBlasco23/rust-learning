# Sum the values

Summing a tree is the same recursion as counting, with values instead of ones: an empty tree sums to `0`, and any other tree is its root value plus the sums of both subtrees.

Write `sum_values` to add up every value in the tree and return the total as an `i32`.

## Examples

- `sum_values(&None)` returns `0`
- A root `2` with leaves `1` and `3` sums to `6`

## Rust tip

Mirror the counting shape: `node.value + sum_values(&node.left) + sum_values(&node.right)`.
