# `split_whitespace` and `trim`

`trim()` removes leading and trailing whitespace. `split_whitespace()` splits on any run of whitespace and skips empty pieces.

Implement `word_count`, `first_word`, and `clean` (trimmed copy).

## Examples

- `word_count("  a  b c ")` is `3`.
- `first_word("hello world")` is `Some("hello")`; `clean("  hi ")` is `"hi"`.

## Rust tip

`split_whitespace` never yields empty strings, unlike `split(' ')` on double spaces.
