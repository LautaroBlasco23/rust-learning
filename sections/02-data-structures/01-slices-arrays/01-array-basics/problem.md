# Array basics

An array has a fixed length known at compile time, written `[i32; 4]` for four integers. Access elements with indexing, and get the length with `.len()`.

Write `sum_array` to return the sum of a `[i32; 4]`, and `first_plus_last` to return the first plus last element of a `[i32; 3]`.

## Examples

- `sum_array([1, 2, 3, 4])` returns `10`
- `first_plus_last([5, 9, 7])` returns `12`

## Rust tip

`arr[0]` is the first element, `arr[arr.len() - 1]` is the last.
