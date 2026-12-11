# Maximum Subarray

Write `max_subarray` to return the largest sum of any single non-empty contiguous subarray. An empty slice returns `0` by convention here.

This teaches Kadane's algorithm: a one-pass DP keeping the best chain ending at each position.

## Examples

- `max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4])` returns `6`
- `max_subarray(&[1, 2, 3])` returns `6`
- `max_subarray(&[-5, -1])` returns `-1`

## Constraints

- The answer can be negative when every element is negative — never assume `0`.
- Empty input returns `0`; otherwise the subarray must be non-empty.

## Rust tip

Restart the current chain at the current element whenever extending it would only shrink the sum: `current = value.max(current + value)`.
