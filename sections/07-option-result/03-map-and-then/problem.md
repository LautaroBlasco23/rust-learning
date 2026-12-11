# `map` and `and_then`

`option.map(f)` applies `f` to a `Some` value and leaves `None` alone. `and_then` is for when `f` itself returns an `Option`, so results do not nest.

Implement `doubled_length` with `map`, and `parse_and_double` with `and_then` plus `map`.

## Examples

- `doubled_length(Some("abc"))` is `Some(6)`.
- `parse_and_double(Some("21"))` is `Some(42)`; `parse_and_double(Some("x"))` is `None`.

## Rust tip

`map` when your function returns a plain value; `and_then` when it returns an `Option` (or `Result`).
