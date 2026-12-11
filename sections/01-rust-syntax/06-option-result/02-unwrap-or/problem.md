# Defaults with `unwrap_or`

`option.unwrap_or(default)` gives you the `Some` value, or the default if it is `None`. `unwrap_or_else` takes a closure so the default is only computed when needed.

Implement `score_or_default` (default `0`, via `unwrap_or`) and `display_name` (default `"anonymous"`, via `unwrap_or_else`).

## Examples

- `score_or_default(Some(7))` is `7`; `score_or_default(None)` is `0`.
- `display_name(None)` is `"anonymous"`.

## Rust tip

Prefer `unwrap_or_else` when computing the fallback is expensive.
