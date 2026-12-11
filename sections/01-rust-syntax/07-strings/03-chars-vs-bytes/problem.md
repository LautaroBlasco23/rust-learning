# Characters vs bytes

A `&str` is UTF-8 bytes. `.len()` counts bytes; `.chars()` iterates Unicode scalar values (characters), which is usually what you want.

Implement `char_count`, `first_char`, and `count_vowels` (a, e, i, o, u — lowercase only) using `chars()`.

## Examples

- `char_count("hello")` is `5`.
- `first_char("")` is `None`; `count_vowels("banana")` is `3`.

## Rust tip

Never index a `&str` by byte — slicing mid-character panics. Iterate with `chars()` instead.
