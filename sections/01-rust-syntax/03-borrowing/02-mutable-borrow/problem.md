# Mutable borrow

A mutable borrow (`&mut T`) lets you modify a value through the borrow without taking ownership. Only one mutable borrow can exist at a time.

Write `append_bang` to push `'!'` onto the borrowed `String`, and `increment` to add `1` to the borrowed integer.

## Examples

- After `append_bang(&mut s)` where `s` is `"hi"`, `s` is `"hi!"`
- After `increment(&mut n)` where `n` is `41`, `n` is `42`

## Rust tip

Dereference a mutable borrow to modify the value: `*counter += 1;`.
