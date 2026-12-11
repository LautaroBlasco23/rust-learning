# Reverse a number

`reverse_number(n)` reverses the decimal digits of `n`, keeping the
sign. Trailing zeros vanish, as leading zeros do in integer outputs.

## Examples

- `reverse_number(123)` returns `321`
- `reverse_number(-123)` returns `-321`
- `reverse_number(100)` returns `1`
- `reverse_number(0)` returns `0`

## Rust tip

Build digit by digit: `rev = rev * 10 + n % 10`; work on `n.abs()` and reapply the sign.
