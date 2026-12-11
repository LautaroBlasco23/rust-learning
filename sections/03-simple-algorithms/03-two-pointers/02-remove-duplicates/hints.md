## Hint 1
The first element is always kept, so start the write index at 1.

## Hint 2
Compare `data[read]` with the last kept element at `write - 1`; copy only when they differ.
