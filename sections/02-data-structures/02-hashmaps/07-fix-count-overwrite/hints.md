## Hint 1

For `"aba"`, the current code returns `1` for `'a'`; why?

## Hint 2

`counts.insert(c, 1)` overwrites whatever count was already stored for `c`.

## Hint 3

Increment the entry instead: `*counts.entry(c).or_insert(0) += 1;`.
