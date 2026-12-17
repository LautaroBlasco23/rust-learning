# Fix the binary search bounds

`binary_search` should find `target` in a sorted ascending slice and return its index as `Some(index)`, or `None` when it is absent. The implementation is complete but its loop condition stops too early, so some elements are never checked.

## Examples

- On `[1, 3, 5, 7, 9]`, `binary_search(..., 1)` returns `Some(0)`
- On `[1, 3, 5, 7, 9]`, `binary_search(..., 9)` returns `Some(4)`
- On `[42]`, `binary_search(..., 42)` returns `Some(0)`
- On `[1, 3, 5, 7, 9]`, `binary_search(..., 4)` returns `None`

## Rust tip

With a half-open `[low, high)` range, the loop must continue while `low < high`; every iteration must shrink the range.
