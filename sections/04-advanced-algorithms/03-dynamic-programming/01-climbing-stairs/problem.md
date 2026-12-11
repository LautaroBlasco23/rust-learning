# Climbing Stairs

Write `climb_stairs` to return the number of distinct ways to climb `n` stairs, taking steps of size `1` or `2`. There is `1` way to climb `0` stairs.

This teaches dynamic programming: build an answer table from small cases up, reusing earlier results.

## Examples

- `climb_stairs(0)` returns `1`
- `climb_stairs(1)` returns `1`
- `climb_stairs(2)` returns `2`
- `climb_stairs(5)` returns `8`

## Constraints

- For `n >= 2`, the number of ways is `ways[n - 1] + ways[n - 2]`.
- Keep `n` small enough that the result fits in a `u64`.

## Rust tip

Fill a `Vec<u64>` of length `n + 1` from index `0` upward, rather than recursing and recomputing.
