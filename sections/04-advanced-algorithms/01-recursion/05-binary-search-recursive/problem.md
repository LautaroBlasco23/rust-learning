# Binary Search Recursively

Write a recursive `binary_search_recursive` function that searches a sorted slice for `target` and returns `Some(index)` if found, or `None` if absent.

This teaches dividing a search range in half with slices and index arithmetic, without a loop.

## Examples

- Searching `[1, 3, 5, 7, 9]` for `5` returns `Some(2)`
- Searching `[1, 3, 5, 7, 9]` for `4` returns `None`
- Searching an empty slice returns `None`

## Constraints

- The slice is sorted in ascending order.
- Use recursion; keep an offset so returned indices refer to the original slice.
- Do not use `contains`, `iter().position`, or the standard binary search.

## Rust tip

A helper function taking `data`, `target`, and an `offset` for the slice's start in the original makes index math much easier.
