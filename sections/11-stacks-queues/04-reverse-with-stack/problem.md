# Reverse with stack

Write `reverse_with_stack` so it returns a new `Vec<i32>` with the input's elements in reverse order, built by pushing everything onto a stack and popping it back out.

This teaches `Vec` used as an explicit stack: last in, first out is exactly what reversal needs.

## Examples

- `reverse_with_stack(&[1, 2, 3])` returns `[3, 2, 1]`
- `reverse_with_stack(&[])` returns `[]`

## Constraints

- Use a local `Vec<i32>` as the stack — no `.rev()` on the iterator

## Rust tip

Push every element, then keep `pop()`ing into the result until the stack returns `None`.
