## Hint 1
Start with `let trimmed = input.trim();` and check `is_empty()` first.

## Hint 2
Parse with `trimmed.parse::<i32>()` and match on the result.

## Hint 3
A parsed value below zero maps to `NegativeValue`; a failed parse maps to `EmptyInput` here.
