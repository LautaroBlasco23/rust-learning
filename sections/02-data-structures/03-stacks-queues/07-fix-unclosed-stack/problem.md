# Fix the unclosed stack

`is_balanced` should return whether a string's brackets (`()`, `[]`, `{}`) are properly nested and all closed. The implementation is complete but returns `true` for input with unmatched opening brackets left on the stack.

## Examples

- `is_balanced("()")` is `true`
- `is_balanced("((")` is `false`
- `is_balanced("([)]")` is `false`
- `is_balanced("")` is `true`

## Rust tip

After scanning the string, every opening bracket must have been matched by a closing bracket, which means the stack must be empty.
