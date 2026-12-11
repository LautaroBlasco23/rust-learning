# Two sum (sorted)

`two_sum_sorted(items, target)` searches a **sorted** slice for two
distinct indices whose values add up to `target`, returning
`Some((lo, hi))`, or `None` if no such pair exists.

Place one index at each end. If the end values sum too high, move the
right index left; too low, move the left index right.

## Examples

- `two_sum_sorted(&[1, 2, 4, 7], 6)` returns `Some((1, 2))`
- `two_sum_sorted(&[1, 2, 4, 7], 20)` returns `None`

## Rust tip

Start with `hi = items.len() - 1` only after checking the slice has at
least two elements — otherwise that subtraction underflows. Loop while
`lo < hi`.
