# Iterate map

Write `sum_values` so it adds up every value in `map` and returns the total.

This teaches iterating a `HashMap` by reference: each item is a `(&K, &V)` pair you can destructure in the loop pattern.

## Examples

- `{"a": 1, "b": 2, "c": 3}` sums to `6`
- An empty map sums to `0`

## Constraints

- Loop over `(key, value)` pairs with a `for` loop; do not clone the map

## Rust tip

`for (_key, value) in map` borrows the entries, so `value` is `&i32` — dereference it with `*value` when adding.
