# Borrow in a loop

While an iterator holds a mutable borrow of a `Vec`, you cannot also mutate the `Vec` itself (for example by pushing). The borrow must end first.

The starter code pushes to `items` inside the `iter_mut` loop and does not compile. Fix `increment_and_append` so the loop that increments every element finishes (ending the borrow), and only then push `0` onto the vector. Return how many elements were incremented.

## Examples

- With `vec![1, 2, 3]`, `increment_and_append` returns `3` and the vector becomes `[2, 3, 4, 0]`

## Rust tip

Do not hold a borrow across a call that mutates the borrowed value. Separate the two steps into sequential blocks.
