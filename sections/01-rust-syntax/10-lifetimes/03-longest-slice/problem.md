# Longest slice

Lifetimes work for slices too. `longest` takes two slices sharing
lifetime `'a` and returns the longer one, borrowing with `'a`.

Write the body: return the longer slice (first on ties), for any `T`.

## Examples

- `longest(&[1, 2], &[3, 4, 5])` returns `&[3, 4, 5]`
- `longest(&['a'], &['b', 'c'])` returns `&['b', 'c']`

## Rust tip

Slices have `len()`, so the same comparison as for strings works here.
