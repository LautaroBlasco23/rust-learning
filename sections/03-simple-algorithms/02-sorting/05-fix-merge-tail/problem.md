# Fix the merge tail

`merge` should merge two sorted ascending slices into one sorted `Vec<i32>`. The implementation is complete but stops as soon as one input is exhausted, dropping whatever remains in the other input.

## Examples

- `merge(&[1, 4], &[2, 3, 5])` returns `[1, 2, 3, 4, 5]`
- `merge(&[], &[1, 2])` returns `[1, 2]`
- `merge(&[1, 2], &[])` returns `[1, 2]`

## Rust tip

After the main two-pointer loop ends, one slice may still have elements. Copy both remaining tails into the result.
