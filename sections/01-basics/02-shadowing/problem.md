# Shadowing

Shadowing creates a new variable with the same name. The new variable can even have a different type.

Start with `x = "42"` (a string), shadow it by parsing it into a `usize`, then shadow that number with `x + 1`.

## Examples

- `shadowing_result()` returns `43`

## Rust tip

Shadowing is different from mutation: each `let x = ...` creates a fresh binding.
