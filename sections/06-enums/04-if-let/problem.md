# `if let`

When a `match` only cares about one variant, `if let` reads better: handle that case, and `else` for the rest.

Implement `greeting`: for `Message::Text`, greet with the text; for anything else, say goodbye.

## Examples

- `greeting(&Message::Text("hi".to_string()))` is `"hello, hi!"`.
- `greeting(&Message::Quit)` is `"bye"`.

## Rust tip

`if let Pattern = value { ... } else { ... }` binds the payload inside the first block only.
