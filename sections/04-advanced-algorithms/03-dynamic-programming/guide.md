## Overlapping subproblems

Dynamic programming applies when a problem breaks into smaller subproblems that repeat. Compute each subproblem once, either top-down with memoisation or bottom-up with a table. The answer to a larger state is built from already-known smaller states.

## Bottom-up tables

A bottom-up solution fills a `Vec` in dependency order. Climbing stairs is Fibonacci in disguise: `ways[i] = ways[i - 1] + ways[i - 2]`, with `ways[0] = 1` and `ways[1] = 1`. Keep only the last two values if you only need the final answer.

```rust
let mut prev = 1;
let mut curr = 1;
for _ in 2..=n {
    let next = prev + curr;
    prev = curr;
    curr = next;
}
```

## Memoisation

Top-down recursion with a cache stores each result the first time it is computed in `Vec<Option<T>>` or a `HashMap`. For Fibonacci, check the cache, recurse only on missing entries, and store before returning.

```rust
fn fib(n: usize, memo: &mut Vec<Option<u64>>) -> u64 {
    if n < 2 { return n as u64; }
    if let Some(v) = memo[n] { return v; }
    let v = fib(n - 1, memo) + fib(n - 2, memo);
    memo[n] = Some(v);
    v
}
```

## Minimum coins and sentinels

For coin change, `dp[a]` is the fewest coins to make `amount = a`. Initialise `dp[0] = 0` and all other entries to `usize::MAX` as "unreachable". For each coin and amount, only add `1` when the previous state is reachable, and take the minimum. Return `None` if the target remains unreachable.

```rust
for &coin in coins {
    for a in coin..=amount {
        let prev = dp[a - coin];
        if prev != usize::MAX {
            dp[a] = dp[a].min(prev + 1);
        }
    }
}
```

## Choosing between states

House robber: `dp[i] = max(dp[i - 1], dp[i - 2] + nums[i])` — either skip the current house or take it and the best up to two back. Maximum subarray (Kadane): track the best sum ending at the current index with `curr = max(x, curr + x)` and the overall `best`. Both can use rolling variables instead of a full table.

```rust
let mut curr = nums[0];
let mut best = nums[0];
for &x in &nums[1..] {
    curr = x.max(curr + x);
    best = best.max(curr);
}
```

## Common mistakes

- Recursing without memoisation, turning a polynomial solution exponential.
- Adding `1` to a `usize::MAX` sentinel and overflowing.
- Forgetting the empty-input or zero-amount base cases.
