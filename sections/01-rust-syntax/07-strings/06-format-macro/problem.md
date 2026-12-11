# `format!` and positional arguments

`format!` builds a `String` from a template like `println!` without printing. `{}` placeholders fill in order; give them names or indices to reuse values.

Implement `greet` and `point_string` with `format!`.

## Examples

- `greet("Ada", 36)` is `"Hello, Ada! You are 36 years old."`
- `point_string(1, 2)` is `"(1, 2)"`.

## Rust tip

`format!("{name} is {age}")` captures local variables by name (Rust 2021+); `{}` with trailing arguments also works.
