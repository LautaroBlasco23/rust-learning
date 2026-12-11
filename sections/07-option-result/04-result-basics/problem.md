# `Result`: success or failure

`Result<T, E>` is `Ok(T)` or `Err(E)`. Use it when a function can fail and the caller must handle the failure.

Implement `divide` (error `"cannot divide by zero"`) and `parse_positive` (error `"not a positive number"`).

## Examples

- `divide(10, 2)` is `Ok(5)`; `divide(10, 0)` is `Err("cannot divide by zero")`.
- `parse_positive("3")` is `Ok(3)`; `parse_positive("-1")` is an `Err`.

## Rust tip

Early-return the error: `if b == 0 { return Err(...); }` before computing the `Ok` value.
