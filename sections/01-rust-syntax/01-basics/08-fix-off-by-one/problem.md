# Fix the off-by-one total

`sum_to` should return the sum of every integer from `1` through `n` inclusive. The implementation in your solution file is complete but contains a bug, so some inputs return the wrong total.

## Examples

- `sum_to(5)` returns `15`
- `sum_to(1)` returns `1`
- `sum_to(0)` returns `0`

## Rust tip

Check the loop range bounds carefully: an exclusive range stops before its end value.
