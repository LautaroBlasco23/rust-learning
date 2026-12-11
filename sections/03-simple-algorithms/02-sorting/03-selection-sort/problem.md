# Selection sort

`selection_sort(data)` sorts a `Vec<i32>` in place, smallest first.

For each position, scan the rest of the vector to find the smallest
value, then swap it into place. The prefix before that position stays
sorted and is never touched again.

## Examples

- `selection_sort(&mut vec![3, 1, 2])` leaves `[1, 2, 3]`
- `selection_sort(&mut vec![9])` leaves `[9]`

## Rust tip

Track the winner's index, not its value: `if data[j] < data[min]`
updates `min`. Swap only once per scan, with `data.swap(i, min)`.
