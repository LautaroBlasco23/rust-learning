## Hint 1

`insert` already returns the `bool` you need — forward it directly from `add_word`.

## Hint 2

`contains` accepts a `&str` even though the set stores `String`s, thanks to borrowed lookup.

## Hint 3

`len()` is derived from the set, so duplicates never inflate it.

