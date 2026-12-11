# HashSet basics

Write `add_word` and `has_word` so a caller can insert words into a `HashSet<String>` and test membership.

This teaches `HashSet`: it stores each value once, `insert` reports whether the value was new, and `contains` tests membership without panicking.

## Examples

- Adding `"rust"` twice: first `true`, second `false`, and the set still has length `1`
- `has_word` on an empty set is `false` for every word

## Constraints

- Keep words as owned `String`s; query with `&str`

## Rust tip

`HashSet::insert` returns `bool` — `true` only when the value was not already present — and `contains` takes a borrowed key.
