## Hint 1

Check the middle element first: equal means done, less means search the right half, greater means search the left half.

## Hint 2

When you slice off the left part, add `mid + 1` to the offset you pass down.

## Hint 3

An empty slice is the base case and returns `None`.
