# Loops

Rust has three loop forms: `loop` (with a `break` value), `while`, and `for` over a range.

Write three small functions: `loop_until` counts up with `loop` and `break`s with the target value, `sum_while` sums `1..=n` with a `while` loop, and `sum_range` sums `1..=n` with a `for` loop.

## Examples

- `loop_until(4)` returns `4`
- `sum_while(4)` returns `10`
- `sum_range(5)` returns `15`

## Rust tip

`loop` can produce a value: `let x = loop { break 42; };`. The range `1..=n` includes `n`.
