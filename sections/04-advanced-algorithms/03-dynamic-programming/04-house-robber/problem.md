# House Robber

Write `house_robber` to return the most money you can loot from a row of houses without robbing two adjacent houses. An empty row yields `0`.

This teaches DP over a slice: at each house, decide to rob it or skip it based on earlier bests.

## Examples

- `house_robber(&[])` returns `0`
- `house_robber(&[5])` returns `5`
- `house_robber(&[2, 7, 9, 3, 1])` returns `12` — houses `2`, `9`, and `1`

## Constraints

- House values are non-negative `u32`s.
- You may rob nothing, so the answer is never negative.

## Rust tip

Track two running bests — "best up to previous house" and "best up to the one before" — and take `max(skip, rob + best two back)` at each step.
