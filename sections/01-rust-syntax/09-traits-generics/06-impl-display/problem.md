# Implement Display

`Display` is the trait behind `format!("{}", value)`. Implementing it
controls how your type prints.

Implement `fmt::Display` for `Point` so it prints as `(x, y)`.

## Examples

- `format!("{}", Point::new(3, -2))` returns `"(3, -2)"`
- `format!("{}", Point::new(0, 0))` returns `"(0, 0)"`

## Rust tip

`Display::fmt` writes into a formatter with `write!` and returns its result.
