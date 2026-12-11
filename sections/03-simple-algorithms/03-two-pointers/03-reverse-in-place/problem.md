# Reverse in place

`reverse_in_place(data)` reverses a `Vec<i32>` in place: the first
element becomes last, the last becomes first, and so on.

Put one index at each end, swap the pair, then step both inward until
they meet or cross.

## Examples

- `reverse_in_place(&mut vec![1, 2, 3])` leaves `[3, 2, 1]`
- `reverse_in_place(&mut vec![1])` leaves `[1]`

## Rust tip

Use `data.swap(lo, hi)` instead of juggling temporaries. Guard
`len() - 1` behind a length check so empty vectors do not underflow.
