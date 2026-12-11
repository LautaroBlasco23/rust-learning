# `Option`: a value or nothing

`Option<T>` is `Some(T)` or `None`. It replaces sentinel values like `-1` or `0` with an explicit "there is no answer".

Implement `find_first_even` (first even number, or `None`) and `head` (first element, or `None` for an empty slice).

## Examples

- `find_first_even(&[1, 3, 4, 6])` is `Some(4)`.
- `head(&[])` is `None`.

## Rust tip

Return `None` when there is no result, and `Some(value)` when there is. Iterators also produce `Option` from `next()`.
