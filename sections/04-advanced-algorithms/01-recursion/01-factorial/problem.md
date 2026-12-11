# Factorial

Write a recursive `factorial` function. `factorial(0)` is `1`, and for `n > 0` it is `n` multiplied by `factorial(n - 1)`.

This teaches the core recursion pattern: a base case that stops the calls, and a smaller recursive call that moves toward it.

## Examples

- `factorial(0)` returns `1`
- `factorial(1)` returns `1`
- `factorial(5)` returns `120`
- `factorial(10)` returns `3628800`

## Constraints

- Use recursion, not a loop.
- Keep inputs small enough that the result fits in a `u64`.

## Rust tip

A recursive call needs an explicit return type just like any other function. Split the work with `if n == 0 { ... } else { ... }`.
