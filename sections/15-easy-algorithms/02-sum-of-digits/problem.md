# Sum of digits

`sum_of_digits(n)` adds up the decimal digits of `n`.

Peel digits off with `% 10` (last digit) and `/ 10` (the rest).

## Examples

- `sum_of_digits(1234)` returns `10`
- `sum_of_digits(0)` returns `0`
- `sum_of_digits(999)` returns `27`

## Rust tip

A `while n > 0` loop covers 0 too, with no special case.
