## Hint 1
`map(|text| ...)` receives the inner value directly, not an `Option`.
## Hint 2
`parse` returns a `Result`; call `.ok()` to get an `Option` suitable for `and_then`.
