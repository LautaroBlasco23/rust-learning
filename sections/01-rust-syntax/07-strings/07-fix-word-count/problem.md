# Fix the word count

`word_count` should count the words in `text`, where words are separated by any amount of whitespace. Leading, trailing, repeated, and newline whitespace must not create extra words, and an empty or whitespace-only string has `0` words.

## Examples

- `word_count("hello world")` returns `2`
- `word_count("")` returns `0`
- `word_count("  a   b  ")` returns `2`
- `word_count("one\ntwo\tthree")` returns `3`

## Rust tip

`split` splits on an exact separator and produces empty pieces; check the standard library for a whitespace-aware split.
