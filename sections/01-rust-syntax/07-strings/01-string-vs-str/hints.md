## Hint 1
`to_string()` on a `&str` allocates an owned copy.
## Hint 2
`as_str()` hands out a borrowed view of a `String` without copying.
