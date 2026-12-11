# Collect into a Vec

Lists are awkward to inspect one node at a time, so this problem converts a list into a `Vec<i32>` holding the same values in the same order. Converting is really just walking with a borrow and pushing each value you pass.

Write `to_vec` to collect the list's values, head first, into a vector.

## Examples

- `to_vec(&None)` returns an empty vector
- A list `1 -> 2 -> 3 -> None` becomes `vec![1, 2, 3]`

## Rust tip

A borrowed walk (like counting) can push `node.value` into a fresh `Vec` as it goes — the list itself is never consumed.
