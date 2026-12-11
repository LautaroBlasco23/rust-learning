# Count vowels

`count_vowels(s)` counts the vowels `a`, `e`, `i`, `o`, `u` in a
string, in both lower and upper case.

## Examples

- `count_vowels("hello")` returns `2`
- `count_vowels("AeIoU")` returns `5`
- `count_vowels("xyz")` returns `0`

## Rust tip

Iterate `s.chars()` and test membership with `"aeiouAEIOU".contains(c)`.
