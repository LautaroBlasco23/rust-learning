## Hint 1

`HashMap::new()` makes an empty map; `insert(key, value)` adds a pair and returns the old value if any.

## Hint 2

`get` borrows, so its result is `Option<&i32>` — use `.copied()` to get an `Option<i32>`.

## Hint 3

Keys are owned here, so store `String` keys with `.to_string()` on the literal.

