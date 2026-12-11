# Palindrome check

`is_palindrome(s)` returns `true` when the string reads the same
forwards and backwards. Comparison is **case-insensitive**.
An empty string is a palindrome.

## Examples

- `is_palindrome("racecar")` returns `true`
- `is_palindrome("Racecar")` returns `true`
- `is_palindrome("hello")` returns `false`

## Rust tip

Lowercase, collect `chars()` into a `Vec<char>`, compare with its reverse.
