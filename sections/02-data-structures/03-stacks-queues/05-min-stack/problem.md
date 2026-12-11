# Min stack

Implement `MinStack`, a stack of `i32`s that can also report its current minimum in constant time: `push`, `pop`, `peek`, and `get_min`.

This teaches keeping auxiliary state beside your data: a parallel stack of running minimums, one entry per element, so `get_min` is just a peek at the top.

## Examples

- Push `3`, `1`, `2`: `get_min` is `Some(1)`; pop the `2`, still `Some(1)`; pop the `1`, now `Some(3)`
- `get_min` on an empty stack is `None`

## Constraints

- `get_min` must be O(1) — keep a second `Vec<i32>` of minimums in sync with every push/pop

## Rust tip

On push, the new minimum is `min(item, current_min)`; on pop, drop both tops together so the stacks never drift apart.
