## Hint 1

Iterating a `&HashMap` yields `(&K, &V)` pairs, collected one at a time by the `for` loop.

## Hint 2

Use `_key` when you do not need the key, to avoid an unused-variable warning.

## Hint 3

Values come out borrowed, so add `*value`, not `value`.

