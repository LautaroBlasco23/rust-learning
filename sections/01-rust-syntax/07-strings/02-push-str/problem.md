# Building a `String` with `push_str` and `push`

Create an empty `String` with `String::new()`, then grow it: `push_str` appends a `&str`, `push` appends one `char`.

Implement `build_label` (`"name: count!"`) and `exclaim` (append `"!!!"`).

## Examples

- `build_label("apples", 3)` is `"apples: 3!"`.
- `exclaim("wow")` is `"wow!!!"`.

## Rust tip

`push` takes a `char` literal like `'!'`; `push_str` takes a string slice like `"!!!"`.
