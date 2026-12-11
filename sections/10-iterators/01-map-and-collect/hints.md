## Hint 1

Adapters are lazy: nothing runs until `collect` consumes the iterator.

## Hint 2

The closure receives `&i32` from `iter()`, so `n * 2` dereferences automatically for `Copy` types.

## Hint 3

Name the return type with the turbofish only if inference needs it — here `-> Vec<i32>` drives `collect`.

