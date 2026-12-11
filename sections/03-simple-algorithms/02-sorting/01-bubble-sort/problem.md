# Bubble sort

`bubble_sort(data)` sorts a `Vec<i32>` in place, smallest first.

Repeatedly walk the vector comparing neighbours. Whenever a pair is
out of order, swap it. The largest unsorted value "bubbles" to the end
of each pass, so later passes can stop one element earlier.

## Examples

- `bubble_sort(&mut vec![3, 1, 2])` leaves `[1, 2, 3]`
- `bubble_sort(&mut vec![])` leaves `[]`

## Rust tip

`Vec::swap(i, j)` exchanges two elements in place — no temporary
variable needed. Ranges like `0..len - 1` exclude the end bound.
