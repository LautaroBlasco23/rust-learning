## Hint 1

`find` hands back a reference to the matched element, so `.copied()` turns it into `Option<i32>`.

## Hint 2

`any` on an empty iterator is `false`; `all` on an empty iterator is `true` — the identities of `||` and `&&`.

## Hint 3

These consumers stop early, so the predicate may run fewer times than there are elements.

