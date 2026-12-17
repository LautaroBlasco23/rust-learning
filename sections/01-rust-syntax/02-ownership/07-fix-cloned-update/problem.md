# Fix the cloned update

`append_world` should append `" world"` to the caller's string in place. The existing implementation is complete but updates the wrong value, so the caller's string is left unchanged.

## Examples

- Starting from `"hello"`, `append_world` leaves the string as `"hello world"`
- Starting from `""`, `append_world` leaves the string as `" world"`

## Rust tip

Mutating a clone only changes the clone. Use the mutable reference directly.
