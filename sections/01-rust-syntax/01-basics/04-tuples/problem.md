# Tuples

A tuple groups several values together. Destructuring with `let (a, b, c) = tuple;` unpacks them into separate variables.

Write `middle_of_three` to unpack a 3-tuple and return only the middle value.

## Examples

- `middle_of_three((1, 2, 3))` returns `2`
- `middle_of_three((10, 20, 30))` returns `20`

## Rust tip

Use `_` for tuple elements you do not need, such as `let (_, middle, _) = t;`.
