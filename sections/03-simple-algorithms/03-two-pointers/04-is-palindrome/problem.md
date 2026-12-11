# Is palindrome

`is_palindrome(chars)` returns `true` when a slice of `char`s reads
the same forwards and backwards.

Walk one index from each end toward the middle. Any mismatched pair
means it is not a palindrome.

## Examples

- `is_palindrome(&['r', 'a', 'c', 'e', 'c', 'a', 'r'])` returns `true`
- `is_palindrome(&['h', 'i'])` returns `false`

## Rust tip

Returning early with `return false` on the first mismatch keeps the
happy path flat — no flag variable needed.
