# Fibonacci

Write a recursive `fibonacci` function. `fibonacci(0)` is `0`, `fibonacci(1)` is `1`, and otherwise it is the sum of the previous two values.

This teaches recursion with two recursive calls — and why keeping inputs small matters, since the naive version repeats a lot of work.

## Examples

- `fibonacci(0)` returns `0`
- `fibonacci(1)` returns `1`
- `fibonacci(6)` returns `8`
- `fibonacci(10)` returns `55`

## Constraints

- Use recursion, not a loop.
- Tests only use small inputs (at most `n = 20`), because the naive recursion is exponential.

## Rust tip

Both recursive calls go in one expression: `fibonacci(n - 1) + fibonacci(n - 2)`.
