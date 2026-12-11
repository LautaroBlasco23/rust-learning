## Hint 1

Height counts nodes, so a lone root is `1`, not `0` — only `None` is `0`.

## Hint 2

Recurse into both subtrees first, take the larger depth, then add `1` for this node.

## Hint 3

`left.max(right)` works directly on two `usize` values.
