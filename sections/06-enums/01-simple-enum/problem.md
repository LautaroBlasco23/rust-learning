# A simple enum

An `enum` lists the possible shapes a value can take. `match` handles each variant.

Implement `opposite` (the direction you turn to face the other way) and `is_vertical` (North or South).

## Examples

- `opposite(Direction::North)` is `Direction::South`.
- `is_vertical(Direction::East)` is `false`.

## Rust tip

Write one `match` arm per variant: `Direction::North => Direction::South`. The compiler checks you covered them all.
