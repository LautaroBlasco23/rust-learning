# The `?` operator

`?` on a `Result` returns the success value, or early-returns the error from your function. It turns nested failure handling into straight-line code.

Implement `parse_and_add`: parse both strings as `i32` (either failure is `Err("invalid number")`) and return their sum.

## Examples

- `parse_and_add("2", "3")` is `Ok(5)`.
- `parse_and_add("2", "x")` is `Err("invalid number")`.

## Rust tip

`?` only works when your function's error type matches. `map_err` converts the parse error into your `String` error first.
