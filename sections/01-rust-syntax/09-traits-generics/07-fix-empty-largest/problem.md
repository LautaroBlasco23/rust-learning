# Fix the empty largest

`largest` should return `Some` with the largest item in the slice, or `None` when the slice is empty. The implementation is complete but panics on an empty slice instead of returning `None`.

## Examples

- `largest(&[3, 9, 4])` returns `Some(9)`
- `largest::<i32>(&[])` returns `None`

## Rust tip

Avoid indexing `items[0]` before checking whether the slice has an element; `items.first()` returns an `Option`.
