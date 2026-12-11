## Hint 1

Build each leaf (`1` and `3`, each with `left: None, right: None`) and place them in the root's fields.

## Hint 2

A child exists iff it is `Some(Box::new(...))`; the leaves' empty sides are `None`.

## Hint 3

The return type is `Option<Box<TreeNode>>`, so the root is wrapped the same way as any child.
