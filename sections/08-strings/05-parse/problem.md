# Parsing with `parse`

`str::parse::<T>()` converts text to a number, returning a `Result`. Trim first if the input may have spaces, and `.ok()` to turn failure into `None`.

Implement `parse_i32` (trim, parse, `None` on failure) and `parse_or_default`.

## Examples

- `parse_i32(" 42 ")` is `Some(42)`; `parse_i32("4x")` is `None`.
- `parse_or_default("bad", 7)` is `7`.

## Rust tip

Annotate the target type: `"42".parse::<i32>()`. The compiler otherwise cannot infer `T`.
