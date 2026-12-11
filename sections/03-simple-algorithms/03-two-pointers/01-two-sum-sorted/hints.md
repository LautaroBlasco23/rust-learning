## Hint 1
Because the slice is sorted, a sum that is too small can only grow by moving `lo` right.

## Hint 2
A sum that is too large must shrink: move `hi` left. Stop when the indices meet.
