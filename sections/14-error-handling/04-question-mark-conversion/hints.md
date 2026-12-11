## Hint 1
Loop over the inputs with a running `total` starting at 0.

## Hint 2
Parse each element with `.parse()?` — `?` returns early on failure, converting via `From`.

## Hint 3
After the loop, wrap the total in `Ok(total)`.
