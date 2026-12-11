# Find, any, all

Write three small searches over a slice: `first_even` finds the first even number, `has_negative` reports whether any number is negative, and `all_positive` checks that every number is positive.

This teaches short-circuiting consumers: `find` stops at the first match, `any` stops at the first `true`, and `all` stops at the first `false`.

## Examples

- `first_even(&[1, 3, 4, 6])` is `Some(4)`; `first_even(&[1, 3])` is `None`
- `all_positive(&[])` is `true` (vacuously); `has_negative(&[])` is `false`

## Constraints

- Use `find`, `any`, and `all` respectively — no manual loops

## Rust tip

`find` returns `Option<&Item>`, so finish with `.copied()`; `any`/`all` already return a plain `bool`.
