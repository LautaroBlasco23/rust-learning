# Fix the climbing stairs loop

`climb_stairs` should return the number of ways to climb `n` stairs when each step is either `1` or `2` stairs. There is `1` way to climb `0` or `1` stairs. The implementation is complete but its loop stops one step too early, so larger values are wrong.

## Examples

- `climb_stairs(0)` returns `1`
- `climb_stairs(2)` returns `2`
- `climb_stairs(3)` returns `3`
- `climb_stairs(5)` returns `8`

## Rust tip

Each value is the sum of the previous two. Check the range bounds of the loop that fills those values.
