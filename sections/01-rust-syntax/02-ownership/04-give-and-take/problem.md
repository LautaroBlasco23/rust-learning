# Give and take

A function can take ownership of a value, modify it, and return ownership to the caller. The caller gets the (modified) value back.

Write `append_exclaim` to take a `String`, append `"!"` to it, and give it back.

## Examples

- `append_exclaim(String::from("wow"))` returns `"wow!"`

## Rust tip

Rebind the parameter as mutable: `let mut text = text;`, then push onto it and return it.
