# Mutate in place

`.iter_mut()` yields mutable references to each element, so a loop can modify the collection in place without rebuilding it.

Write `double_all` to double every element of a `Vec<i32>` in place, and `set_first` to set the first element of a slice (doing nothing for an empty slice).

## Examples

- After `double_all(&mut vec![1, 2, 3])`, the vector is `[2, 4, 6]`
- After `set_first(&mut [0, 9], 5)`, the slice is `[5, 9]`

## Rust tip

`for x in v.iter_mut() { *x *= 2; }` dereferences each mutable reference to change the stored value.
