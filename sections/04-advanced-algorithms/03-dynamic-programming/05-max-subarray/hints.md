## Hint 1

Track `current`: the best sum of a subarray ending exactly at the previous element.

## Hint 2

At each element, either extend the chain or restart at that element: `current = value.max(current + value)`.

## Hint 3

Seed both `current` and `best` with the first element so all-negative inputs work.
