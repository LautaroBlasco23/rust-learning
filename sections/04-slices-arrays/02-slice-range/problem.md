# Slice range

A slice is a view over part of a collection. `&nums[1..4]` borrows elements from index `1` up to (but not including) index `4`.

Write `middle_slice` to return elements `1..4` of a slice, and `last_two` to return its final two elements.

## Examples

- `middle_slice(&[1, 2, 3, 4, 5])` returns `[2, 3, 4]`
- `last_two(&[1, 2, 3, 4, 5])` returns `[4, 5]`

## Rust tip

Ranges: `a..b` excludes `b`, `a..=b` includes it, and `a..` runs to the end.
