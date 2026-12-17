# Fix the zero division

`checked_div` should return `Some(a / b)` when `b` is not zero, and `None` when `b` is zero. The implementation is complete but handles the zero-divisor case incorrectly.

## Examples

- `checked_div(10, 2)` returns `Some(5)`
- `checked_div(10, 0)` returns `None`

## Rust tip

`Option` represents a value that may be absent; return `None` when division is undefined.
