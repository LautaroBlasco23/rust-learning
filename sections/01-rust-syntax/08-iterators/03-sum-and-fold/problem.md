# Sum and fold

Write `total_sum` with `sum` and `total_product` with `fold`, so both reduce a slice to a single `i32`.

This teaches the two reduction shapes: `sum` for plain addition, and `fold` when the step is not built in — here, multiplication starting from `1`.

## Examples

- `total_sum(&[1, 2, 3])` is `6`; `total_product(&[2, 3, 4])` is `24`
- Both return their identity (`0` / `1`) on empty input

## Constraints

- `total_sum` must use `sum`; `total_product` must use `fold` with initial value `1`

## Rust tip

`fold(init, f)` threads an accumulator: each step calls `f(acc, item)` and feeds the result to the next item.
