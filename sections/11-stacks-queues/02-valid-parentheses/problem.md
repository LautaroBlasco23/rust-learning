# Valid parentheses

Write `is_valid` so it reports whether every closing bracket in `s` matches the most recent unmatched opening bracket.

This teaches using a `Vec<char>` as a stack for matching: push openers, and for each closer require the stack top to be its partner.

## Examples

- `is_valid("()[]{}")` is `true`; `is_valid("(]")` is `false`
- `is_valid("([)]")` is `false` — the `)` arrives while `[` is on top
- `is_valid("")` is `true`

## Constraints

- Handle only `()`, `[]`, `{}`, ignore nothing else (inputs contain only brackets)

## Rust tip

Match the popped opener against the closer, e.g. `Some('(') if c == ')'`, and remember the stack must end empty.
