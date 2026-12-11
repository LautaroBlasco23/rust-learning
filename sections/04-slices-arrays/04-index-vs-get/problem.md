# Index vs get

Indexing with `nums[idx]` panics when `idx` is out of bounds. The `.get(idx)` method instead returns an `Option`, so you can handle the missing case gracefully.

Write `item_or_minus_one` to return the element at `idx`, or `-1` when there is no such element.

## Examples

- `item_or_minus_one(&[10, 20, 30], 1)` returns `20`
- `item_or_minus_one(&[10, 20, 30], 5)` returns `-1`
- `item_or_minus_one(&[], 0)` returns `-1`

## Rust tip

`nums.get(idx).copied().unwrap_or(-1)` turns `Option<&i32>` into an `i32` with a fallback.
