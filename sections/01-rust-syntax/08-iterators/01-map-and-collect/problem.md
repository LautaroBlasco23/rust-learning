# Map and collect

Write `doubled` so it returns a new `Vec<i32>` with every input doubled.

This teaches the iterator pipeline: `map` transforms each element with a closure, and `collect` gathers the results into a `Vec`.

## Examples

- `doubled(&[1, 2, 3])` returns `[2, 4, 6]`
- `doubled(&[])` returns `[]`

## Constraints

- Use `iter().map(...).collect()` — no manual index loop

## Rust tip

Iterating a slice by reference yields `&i32`, so copy each item with `.copied()` or dereference it inside the closure.
