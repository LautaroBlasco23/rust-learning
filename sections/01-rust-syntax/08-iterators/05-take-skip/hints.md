## Hint 1

Order matters in the chain: `skip` first discards a prefix, then `take` caps what remains.

## Hint 2

Out-of-range counts are not errors — `skip` beyond the end just produces an empty iterator.

## Hint 3

Copy the items out with `.copied()` before collecting into an owned `Vec<i32>`.

