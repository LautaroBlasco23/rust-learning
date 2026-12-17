## Hint 1

The nested loop compares every pair of positions, which is O(n²).

## Hint 2

You only need to know whether a value has appeared before, not where.

## Hint 3

Track seen values in a `HashSet`; a failed `insert` means a duplicate.
