# Coin Change

Write `coin_change` to return the fewest coins needed to make `amount` from the given denominations (unlimited coins of each), or `None` if the amount cannot be made. Making `0` needs `0` coins.

This teaches DP over amounts: each entry is the best answer for a smaller amount.

## Examples

- `coin_change(&[1, 2, 5], 11)` returns `Some(3)` — `5 + 5 + 1`
- `coin_change(&[2], 3)` returns `None`
- `coin_change(&[1, 5, 10], 0)` returns `Some(0)`

## Constraints

- Coin denominations are positive; you may use each any number of times.
- Return `None` when the amount is impossible, not a large sentinel.

## Rust tip

A `Vec<Option<u32>>` table works well: `None` means "not reachable yet", and comparing candidates skips unreachable states.
