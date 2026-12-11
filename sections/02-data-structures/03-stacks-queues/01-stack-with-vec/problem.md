# Stack with Vec

Implement a generic `Stack<T>` backed by a `Vec<T>`: `push` adds on top, `pop` removes the newest item, and `peek` borrows the top item without removing it.

This teaches using a `Vec` as a stack: the end of the vector is the top, so `push`/`pop`/`last` are all constant-time operations there.

## Examples

- Push `1`, then `2`: `peek` is `Some(&2)`, `pop` gives `Some(2)`, then `Some(1)`, then `None`
- `pop`/`peek` on an empty stack return `None`, never panic

## Constraints

- Store items in a single `Vec<T>` field; `len` and `is_empty` must reflect it

## Rust tip

`Vec::pop` already returns `Option<T>` and `Vec::last` returns `Option<&T>` — delegate to them.
