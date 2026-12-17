# Optimize modular exponentiation

`pow_mod(base, exp, modulus)` returns `base` raised to the power `exp`, modulo `modulus` (with `modulus >= 1`). The current implementation is correct but loops `exp` times, which is O(exp). Rewrite it so it runs in O(log exp) time while keeping the same results.

The test suite includes a performance check that fails unless the implementation is fast enough.

## Examples

- `pow_mod(2, 10, 1000)` returns `24`
- `pow_mod(5, 0, 1000)` returns `1`
- `pow_mod(2, 3, 5)` returns `3`

## Rust tip

Use binary exponentiation: square the base and halve the exponent each step, multiplying into the result whenever the current exponent is odd.
