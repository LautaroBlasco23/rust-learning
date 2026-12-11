# Merge two sorted slices

`merge_two_sorted(a, b)` takes two slices that are each sorted
smallest-first and returns a new sorted `Vec<i32>` holding all of
their elements.

Compare the front elements of both slices, push the smaller one, and
advance that slice. When one slice runs out, copy the rest of the
other.

## Examples

- `merge_two_sorted(&[1, 3, 5], &[2, 4])` returns `[1, 2, 3, 4, 5]`
- `merge_two_sorted(&[], &[1])` returns `[1]`

## Rust tip

`Vec::with_capacity(a.len() + b.len())` reserves room up front, so
`push` never needs to grow the allocation.
