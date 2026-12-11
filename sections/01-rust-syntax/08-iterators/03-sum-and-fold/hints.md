## Hint 1

`sum()` works directly on `iter()` over a slice because std implements `Sum` for `&i32` — `.copied().sum()` also works.

## Hint 2

`fold(1, ...)` starts the accumulator at `1`, which is why an empty slice product is `1`.

## Hint 3

Each fold step returns the new accumulator; the last step's value is the result.

