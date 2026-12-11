## Hint 1

`filter` borrows its predicate argument, so elements arrive as `&Item`; copying with `.copied()` makes the closure read plain `i32`.

## Hint 2

A predicate returning `false` simply skips that element — no `else` branch needed.

## Hint 3

Chaining `filter` before `collect` preserves the original order.

