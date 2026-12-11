# If as an expression

In Rust, `if` is an expression: it can produce a value that you assign or return.

Write `label` so it returns `"excellent"` for scores of 90 or more, `"good"` for 70 or more, and `"keep practicing"` otherwise.

## Examples

- `label(95)` returns `"excellent"`
- `label(80)` returns `"good"`
- `label(40)` returns `"keep practicing"`

## Rust tip

Every branch of an `if` expression used as a value must produce the same type.
