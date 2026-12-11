# Swap values

`std::mem::swap` exchanges two values of the same type in place, with no manual temporary variable.

Write `swap_pair` to swap two `String`s and `swap_ints` to swap two integers, both using `std::mem::swap`.

## Examples

- `swap_pair("a".into(), "b".into())` returns `("b", "a")`
- `swap_ints(1, 2)` returns `(2, 1)`

## Rust tip

`std::mem::swap(&mut a, &mut b)` needs mutable references to both values.
