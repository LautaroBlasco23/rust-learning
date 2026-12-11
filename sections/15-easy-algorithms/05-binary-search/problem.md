# Binary search

`binary_search(items, target)` searches a **sorted** slice and returns
`Some(index)` of the target, or `None` if absent.

Inspect the middle element repeatedly: go right if the target is
larger, left if smaller.

## Examples

- `binary_search(&[1, 3, 5, 7], 5)` returns `Some(2)`
- `binary_search(&[1, 3, 5, 7], 4)` returns `None`

## Rust tip

Keep bounds with exclusive high: `mid = (low + high) / 2`.
