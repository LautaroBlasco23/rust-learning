# Iterate with indices

`.iter()` walks over references to the elements. Adding `.enumerate()` pairs each element with its index, giving `(index, element)` tuples.

Write `indexed_labels` to turn a slice of integers into labels like `"0:10"`, one per element.

## Examples

- `indexed_labels(&[10, 20])` returns `vec!["0:10", "1:20"]`
- `indexed_labels(&[])` returns `vec![]`

## Rust tip

Destructure the pair in the loop header: `for (i, x) in nums.iter().enumerate()`.
