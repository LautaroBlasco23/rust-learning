# Methods in an impl block

Methods live in an `impl` block for a struct. A method with `&self` can read the value's fields.

Implement `area` (width times height) and `is_square` for `Rectangle`.

## Examples

- A 3 by 4 rectangle has area `12` and is not a square.
- A 5 by 5 rectangle is a square.

## Rust tip

Call a method with dot syntax: `rect.area()`. Inside, `self.width` reads a field of the receiver.
