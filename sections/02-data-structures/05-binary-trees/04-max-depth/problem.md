# Height of the tree

The depth (height) of a tree is the length of the longest root-to-leaf path, measured in nodes. An empty tree has depth `0`; otherwise the depth is one plus the deeper of the two subtree depths.

Write `max_depth` to return the tree's height.

## Examples

- `max_depth(&None)` returns `0`, and a single node returns `1`
- A root with a left chain of two more nodes has depth `3`

## Rust tip

After recursing into both sides, combine them with `std::cmp::max(left_depth, right_depth)` — here you can also just use `.max(...)` on the two numbers.
