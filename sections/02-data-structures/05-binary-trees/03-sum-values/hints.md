## Hint 1

The empty tree contributes `0`, so no special-casing is needed at the top level.

## Hint 2

Each node adds its own `value` to the recursive sums of both children.

## Hint 3

Negative values need no extra work — ordinary `i32` addition handles them.
