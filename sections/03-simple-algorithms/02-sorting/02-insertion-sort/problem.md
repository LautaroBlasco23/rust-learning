# Insertion sort

`insertion_sort(data)` sorts a `Vec<i32>` in place, smallest first.

Take the next value and insert it into the sorted part on its left:
shift every larger value one step right, then drop the value into the
gap that opens up.

## Examples

- `insertion_sort(&mut vec![4, 2, 3, 1])` leaves `[1, 2, 3, 4]`
- `insertion_sort(&mut vec![1, 2, 3])` leaves `[1, 2, 3]`

## Constraints

Handle empty and single-element vectors without panicking.

## Rust tip

Guard the shifting loop with `j > 0 && data[j - 1] > key` — `&&`
short-circuits, so the index is never evaluated at `j == 0`.
