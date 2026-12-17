# Optimize pair-sum search

`has_pair_sum` decides whether two distinct positions in a sorted ascending slice add up to `target`. The current implementation checks all pairs in O(n²) time. Rewrite it so it runs in O(n) time while keeping the same behavior.

The test suite includes a performance check that fails unless the implementation is fast enough.

## Examples

- `has_pair_sum(&[1, 2, 4, 7, 11], 9)` returns `true` (2 + 7)
- `has_pair_sum(&[1, 2, 4, 7, 11], 20)` returns `false`
- `has_pair_sum(&[], 0)` returns `false`
- `has_pair_sum(&[5], 10)` returns `false`

## Rust tip

Because the slice is sorted, start one pointer at each end. If the sum is too small, move the left pointer right; if it is too large, move the right pointer left.
