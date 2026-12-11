## Hint 1
Lowercase with `s.to_lowercase()`, then collect `chars()` into a `Vec<char>`.

## Hint 2
Compare forward with reverse: `chars.iter().eq(chars.iter().rev())`.

## Hint 3
Empty and single-char strings need no special case.
