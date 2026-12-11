## Hint 1

Slice indexing `data[0]` is the first element, and `&data[1..]` is everything after it.

## Hint 2

The empty slice is the base case and sums to `0`.

## Hint 3

Each call should shrink the slice from the front by one element.
