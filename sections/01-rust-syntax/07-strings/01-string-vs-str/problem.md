# Owned `String` vs borrowed `&str`

`String` owns its text; `&str` borrows a slice of text. Convert with `to_string()` (borrowed to owned) and `as_str()` (owned to borrowed).

Implement `to_owned`, `to_str`, and `shout` (uppercase copy).

## Examples

- `to_owned("hi")` is the `String` `"hi"`.
- `shout("hey")` is `"HEY"`.

## Rust tip

`&str` is often an argument type (flexible input); `String` is what you store in a struct field (owned data).
