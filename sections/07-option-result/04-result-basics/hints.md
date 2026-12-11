## Hint 1
Check the failing condition first and `return Err(...)` before the success path.
## Hint 2
`parse::<u32>()` already rejects negatives, so map any parse error to your message with `map_err`.
