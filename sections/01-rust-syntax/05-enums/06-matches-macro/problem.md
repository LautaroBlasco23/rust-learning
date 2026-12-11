# The `matches!` macro

`matches!(value, Pattern)` expands to `true` when the value matches the pattern, `false` otherwise — no `match` needed for a yes/no question.

Implement `is_click` and `is_resize` using `matches!`.

## Examples

- `is_click(&Event::Click)` is `true`; `is_click(&Event::KeyPress('a'))` is `false`.
- `is_resize(&Event::Resize(800, 600))` is `true`.

## Rust tip

`matches!(e, Event::Resize(..))` tests the variant while ignoring its payload.
