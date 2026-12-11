## Hint 1

Pushing in order and popping reverses it, because `pop` always takes the most recent item.

## Hint 2

`while let Some(item) = stack.pop()` drains the stack and stops cleanly at `None`.

## Hint 3

Items are borrowed from the slice, so push `*item` (they are `Copy`).

