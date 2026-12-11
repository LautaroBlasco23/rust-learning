# Remove duplicates

`remove_duplicates(data)` compacts a **sorted** `Vec<i32>` in place so
each distinct value appears once, and returns the new length. Values
after the returned length are ignored.

Use a read index scanning the vector and a write index marking where
the next distinct value belongs. Copy a value only when it differs
from the last one kept.

## Examples

- `remove_duplicates(&mut vec![1, 1, 2])` returns `2`, leaving `[1, 2, ..]`
- `remove_duplicates(&mut vec![])` returns `0`

## Rust tip

Because the input is sorted, duplicates sit side by side — comparing
each value with the last kept one is enough to spot them.
