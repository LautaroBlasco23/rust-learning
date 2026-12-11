## Hint 1

The cache has one slot per `n` from `0` to your input: `vec![None; n + 1]`.

## Hint 2

Check `cache[n]` first — if it is `Some`, return it immediately without recursing.

## Hint 3

Store the computed value in `cache[n]` before returning it, so each `n` is solved once.
