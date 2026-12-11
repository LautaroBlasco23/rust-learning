## Hint 1
Parsing into `i32` with `?` handles bad input free: `ParseIntError` converts into the boxed error.

## Hint 2
For negatives, return `Err("negative value".into())`.

## Hint 3
Zero is allowed — only values below zero are errors.
