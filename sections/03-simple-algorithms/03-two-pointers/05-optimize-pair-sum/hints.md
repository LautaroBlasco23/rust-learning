## Hint 1

The nested loops try every pair, which is O(n²).

## Hint 2

The input is already sorted; use that ordering to eliminate many pairs at once.

## Hint 3

Keep a left and right pointer. If `sorted[left] + sorted[right]` is too small, only `left` can increase; if too large, only `right` can decrease.
