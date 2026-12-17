# Fix the power base case

`power` should return `base` raised to the power `exp`, including `power(base, 0) == 1`. The recursive implementation is complete but its base case returns the wrong value.

## Examples

- `power(2, 0)` returns `1`
- `power(2, 3)` returns `8`
- `power(-3, 3)` returns `-27`

## Rust tip

Any nonzero number to the zeroth power is `1`; the recursive multiplication builds on that identity.
