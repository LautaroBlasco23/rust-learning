## Hint 1

Chain `.enumerate()` after `.iter()` to get `(index, &value)` pairs.


## Hint 2

Destructure in the loop header: `for (i, x) in ...`.


## Hint 3

Format with `format!("{}:{}", i, x)` and push onto a new `Vec`.
