# Converting between `Option` and `Result`

`ok_or(err)` turns `Some(v)` into `Ok(v)` and `None` into `Err(err)`. `transpose` swaps `Option<Result<T, E>>` with `Result<Option<T>, E>`.

Implement `require_name` with `ok_or` and `transpose_first` with `transpose`.

## Examples

- `require_name(Some("Ada"))` is `Ok("Ada")`; `require_name(None)` is `Err("name is required")`.
- `transpose_first(Some(Ok(3)))` is `Ok(Some(3))`; `transpose_first(None)` is `Ok(None)`.

## Rust tip

Use `ok_or_else(|| ...)` when building the error is expensive — it only runs for `None`.
