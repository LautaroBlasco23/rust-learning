# Fix the empty slice range

`sum_rest` should return the sum of every element after the first one. For a slice with zero or one element there is nothing to sum, so it should return `0` rather than panic. The implementation is complete but uses an indexing range that panics on an empty slice.

## Examples

- `sum_rest(&[10, 1, 2, 3])` returns `6`
- `sum_rest(&[7])` returns `0`
- `sum_rest(&[])` returns `0`

## Rust tip

Slicing with `values[1..]` panics when there is no index `1`. Iterators such as `skip(1)` handle short slices gracefully.
