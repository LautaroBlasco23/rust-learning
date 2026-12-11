## Hint 1
Chain: `input.trim().parse().map_err(|_| AppError::InvalidNumber)?`.

## Hint 2
Annotate `let age: u32` — parsing needs a target type.

## Hint 3
Then check `if age > 150` and return `AppError::TooOld(age)`.
