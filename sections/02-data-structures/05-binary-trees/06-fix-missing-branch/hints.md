## Hint 1

For a root with a left child and a right child, which child's value is missing from the result?

## Hint 2

The recursive call only sums `n.left`.

## Hint 3

Add `+ sum_values(&n.right)` to the `Some(n)` arm.
