## Hint 1

The base case is `None -> 0`; each present node contributes `1` plus both subtrees.

## Hint 2

Recurse on `&node.left` and `&node.right` — borrowing, so the tree stays intact.

## Hint 3

Don't forget the right subtree; a common bug is counting only the left spine.
