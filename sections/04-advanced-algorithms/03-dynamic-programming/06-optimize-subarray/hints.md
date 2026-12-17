## Hint 1

The current code tries all O(n²) pairs of start and end positions.

## Hint 2

You do not need to restart the sum at every position; the best subarray ending at `i` either extends the best one ending at `i - 1` or starts fresh at `nums[i]`.

## Hint 3

Use Kadane's algorithm: `current = max(nums[i], current + nums[i])` and track the maximum `current`.
