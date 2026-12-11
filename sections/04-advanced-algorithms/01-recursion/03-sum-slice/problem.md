# Sum a Slice Recursively

Write a recursive `sum_slice` function that adds up every element of a slice, without using a loop. An empty slice sums to `0`.

This teaches recursing over slices: handle the first element, then recurse on the rest of the slice.

## Examples

- `sum_slice(&[])` returns `0`
- `sum_slice(&[1, 2, 3, 4])` returns `10`
- `sum_slice(&[-1, 5, -2])` returns `2`

## Constraints

- Use recursion, not a loop, iterator, or `sum()`.
- The input is a slice `&[i32]`, so work with indices or slicing, not ownership.

## Rust tip

`&data[1..]` gives you the rest of the slice as a new slice. An empty slice is the base case — check `is_empty()` first.
