# Fix the fold identity

`product` should return the product of all numbers in the slice, with the empty slice returning `1`. The implementation is complete but always returns `0` because of its fold seed.

## Examples

- `product(&[2, 3, 4])` returns `24`
- `product(&[5])` returns `5`
- `product(&[])` returns `1`

## Rust tip

`fold` starts with an accumulator value. For multiplication, that starting value must be the multiplicative identity, not zero.
