## Hint 1

`dp[0]` is `Some(0)`; every other amount starts as `None` (unreachable).

## Hint 2

For each amount, try every coin that fits and look at `dp[amount - coin]`, adding one coin.

## Hint 3

Keep the smallest candidate, and skip coins whose previous amount is `None`.
