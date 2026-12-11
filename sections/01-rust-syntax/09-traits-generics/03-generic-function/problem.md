# Generic functions

A function can be **generic** over a type parameter `T`, so one function
works for many types. A **trait bound** like `PartialOrd` promises the
compiler that values of `T` can be compared.

Write `max_value` so it returns the larger of its two arguments.

## Examples

- `max_value(3, 7)` returns `7`
- `max_value(2.5, 1.5)` returns `2.5`
- `max_value('a', 'c')` returns `'c'`

## Rust tip

With `T: PartialOrd`, comparing with `>` is allowed inside the function.
