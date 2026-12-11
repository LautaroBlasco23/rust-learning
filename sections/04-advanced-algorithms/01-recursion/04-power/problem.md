# Power

Write a recursive `power` function computing `base` raised to `exp`. Anything raised to `0` is `1`.

This teaches a simpler recursion shape where each call multiplies once and shrinks the exponent toward zero.

## Examples

- `power(2, 0)` returns `1`
- `power(2, 10)` returns `1024`
- `power(3, 4)` returns `81`
- `power(-2, 3)` returns `-8`

## Constraints

- Use recursion, not `pow()` or a loop.
- Keep results within `i64` range.

## Rust tip

`exp` is a `u32`, so it can never go below `0` — the base case `exp == 0` is all you need to guard against.
