# FizzBuzz

The classic warm-up. `fizz_buzz(n)` returns one string per number from
1 to `n` inclusive: multiples of 3 are `"Fizz"`, of 5 are `"Buzz"`,
of both are `"FizzBuzz"`, everything else is the number itself.

## Examples

- `fizz_buzz(5)` returns `["1", "2", "Fizz", "4", "Buzz"]`
- `fizz_buzz(0)` returns an empty vector

## Rust tip

Check divisibility with `%`: `i % 3 == 0`.
