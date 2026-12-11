# Copy types

Simple types such as integers, floats, `bool`, and `char` implement the `Copy` trait. Passing them to a function copies the value instead of moving it, so the original stays usable.

Write `bonus_and_salary` to return the original salary together with the salary plus a `500` bonus.

## Examples

- `bonus_and_salary(1000)` returns `(1000, 1500)`

## Rust tip

Because `i32` is `Copy`, `salary` is still usable after computing `salary + 500`. A `String` in the same spot would have been moved.
