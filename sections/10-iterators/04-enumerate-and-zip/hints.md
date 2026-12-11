## Hint 1

`enumerate` yields `(usize, &Item)` starting at `0` — add 1 for human-friendly labels.

## Hint 2

`zip` ends when either side ends, so mismatched lengths truncate instead of panicking.

## Hint 3

The tuple from `zip` is `(&&str, &i32)` here; convert each side to its owned type in the `map` step.

