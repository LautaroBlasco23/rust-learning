## Hint 1

A closure captures by the least restrictive borrow it needs — here `factor` and `base` are `Copy`, so either way works.

## Hint 2

Prefix with `move` when the closure escapes the function, so it owns what it captured.

## Hint 3

`impl Fn(i32) -> i32` in the return type hides the unnameable closure type while promising callers it can be called repeatedly.

