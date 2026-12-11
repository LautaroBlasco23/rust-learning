# One mutable or many shared

Rust allows many shared borrows at once, but only one mutable borrow of a value at a time.

The starter code creates two mutable borrows of the same `String` and uses both, which the borrow checker rejects. Fix `exclaim_twice` so each mutable borrow ends before the next one begins: put each borrow in its own scope `{ ... }`, or drop the first borrow before creating the second.

## Examples

- `exclaim_twice()` returns `"hi!!"`

## Rust tip

A borrow ends at its last use. Scoping `{ let r = &mut s; ... }` makes the end of the borrow explicit.
