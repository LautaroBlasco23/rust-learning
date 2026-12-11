# Filter

Write `evens` so it returns only the even numbers from `nums`, in their original order.

This teaches `filter`: keep an element only when the predicate closure returns `true` for it.

## Examples

- `evens(&[1, 2, 3, 4])` returns `[2, 4]`
- `evens(&[1, 3, 5])` returns `[]`

## Constraints

- Use `filter` with a predicate closure; the input order must be preserved

## Rust tip

The `filter` closure gets `&&i32` from `iter()`, so write the predicate as `|&&n| n % 2 == 0` or copy first with `.copied()`.
