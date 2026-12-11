# `while let`

`while let` loops while a pattern keeps matching — perfect for draining a `Vec` with `pop`, which returns `Option`.

Implement `drain_sum`: repeatedly pop values off the vector and add them up until it is empty.

## Examples

- `drain_sum(vec![1, 2, 3])` is `6`.
- `drain_sum(vec![])` is `0`.

## Rust tip

`vec.pop()` returns `Some(value)` or `None`. `while let Some(v) = stack.pop()` runs until the vector is empty.
