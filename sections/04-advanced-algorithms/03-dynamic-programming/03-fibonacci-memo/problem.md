# Fibonacci with Memoization

Write `fibonacci_memo` to compute the `n`th Fibonacci number using a `Vec` cache so each value is computed only once. `fibonacci_memo(0)` is `0` and `fibonacci_memo(1)` is `1`.

This teaches memoization — top-down DP: cache recursion results in a table indexed by `n`.

## Examples

- `fibonacci_memo(0)` returns `0`
- `fibonacci_memo(10)` returns `55`
- `fibonacci_memo(30)` returns `832040`

## Constraints

- Use a `Vec<Option<u64>>` cache (or equivalent table) inside the function.
- Must handle `n = 30` instantly, unlike the naive recursion.

## Rust tip

Give a nested helper the cache as `&mut Vec<Option<u64>>`; check the cache before recursing, and store the result before returning it.
