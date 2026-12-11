# Integer types

Different integer types have different ranges. Use `as` to convert a value from one numeric type to another.

Write `to_byte` to convert an `i32` into a `u8` (a byte-sized unsigned integer).

## Examples

- `to_byte(42)` returns `42`
- `to_byte(0)` returns `0`
- `to_byte(255)` returns `255`

## Rust tip

`value as u8` performs the conversion. You can also annotate a binding: `let b: u8 = value as u8;`.
