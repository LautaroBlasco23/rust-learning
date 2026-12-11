# Vec push

A `Vec` grows at runtime. Create an empty one with `Vec::new()`, then add elements with `.push(value)` (the vector must be `mut`).

Write `build_vec` to return a `Vec` containing `1, 2, ..., n` in order.

## Examples

- `build_vec(3)` returns `vec![1, 2, 3]`
- `build_vec(0)` returns `vec![]`

## Rust tip

`Vec::new()` needs a type annotation from context; the return type `Vec<i32>` provides it here.
