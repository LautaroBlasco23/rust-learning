## Hint 1
`s.parse()` fails with `ParseIntError`, but your function returns `String` errors — convert with `map_err` before `?`.
## Hint 2
After the two `?` lines, both values are plain `i32`s you can add.
