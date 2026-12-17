# Optimize duplicate detection

`has_duplicate` returns whether the slice contains any value more than once. The current implementation is correct but uses a nested loop and runs in O(n²) time. Rewrite it so it runs in O(n) time while keeping the same behavior.

The test suite includes a performance check that fails unless the implementation is fast enough.

## Examples

- `has_duplicate(&[1, 2, 3, 1])` returns `true`
- `has_duplicate(&[1, 2, 3, 4])` returns `false`
- `has_duplicate(&[])` returns `false`

## Rust tip

Use a `HashSet` to remember values already seen. Average insertion and lookup are O(1), so one pass over the slice is O(n).
