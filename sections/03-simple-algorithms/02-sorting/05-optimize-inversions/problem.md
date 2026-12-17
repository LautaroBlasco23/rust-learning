# Optimize inversion counting

An inversion in a slice is a pair of indices `i < j` with `nums[i] > nums[j]`. `count_inversions` currently counts all pairs with a nested loop in O(n²) time. Rewrite it so it runs in O(n log n) time while returning the same count.

The test suite includes a performance check that fails unless the implementation is fast enough.

## Examples

- `count_inversions(&[2, 4, 1, 3, 5])` returns `3`
- `count_inversions(&[1, 2, 3])` returns `0`
- `count_inversions(&[3, 2, 1])` returns `3`

## Rust tip

Count inversions during merge sort: when the right half's value is smaller than the left half's current value, every remaining element in the left half forms an inversion with it.
