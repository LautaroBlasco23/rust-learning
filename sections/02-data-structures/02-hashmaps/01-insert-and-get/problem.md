# Insert and get

Write `insert_and_get` so it creates a `HashMap<String, i32>`, inserts the pair `"answer" -> 42`, and reads the value back.

This teaches the core `HashMap` idea: `insert` stores a pair, and `get` looks a key up without panicking when it is missing.

## Examples

- `insert_and_get()` returns `Some(42)`
- Looking up a key that was never inserted returns `None`, not a panic

## Constraints

- Return `Option<i32>`, using `get(...).copied()` to turn `Option<&i32>` into `Option<i32>`

## Rust tip

`HashMap::get` returns `Option<&V>`. Calling `.copied()` on it gives you an owned `Option<V>` when `V: Copy`.
