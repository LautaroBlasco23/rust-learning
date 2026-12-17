## Hint 1

What value does `push_str` modify in the current implementation?

## Hint 2

`text.clone()` creates a separate `String`; the caller's string never changes.

## Hint 3

Call `text.push_str(" world");` directly on the reference.
