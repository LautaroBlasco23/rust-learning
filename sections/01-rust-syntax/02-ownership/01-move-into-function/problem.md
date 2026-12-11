# Move into a function

Passing an owned value such as a `String` into a function moves it. After the call, the caller can no longer use that `String`.

Write `consume_and_len` to take ownership of a `String` and return its length in bytes.

## Examples

- `consume_and_len(String::from("hello"))` returns `5`
- `consume_and_len(String::from(""))` returns `0`

## Rust tip

The parameter owns the `String` for the duration of the function; when the function ends, the `String` is dropped.
