# Optimize maximum subarray

`max_subarray` returns the maximum sum of any contiguous subarray of a non-empty slice. The current implementation checks every start and end position in O(n²) time. Rewrite it so it runs in O(n) time while keeping the same behavior.

The test suite includes a performance check that fails unless the implementation is fast enough.

## Examples

- `max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4])` returns `6`
- `max_subarray(&[1])` returns `1`
- `max_subarray(&[-3, -1, -2])` returns `-1`

## Rust tip

Kadane's algorithm tracks the best sum ending at the current position. At each element, either extend the current subarray or start a new one there.
