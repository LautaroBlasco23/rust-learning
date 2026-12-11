# Struct update syntax

When you want to copy most fields from an existing value and change a few, use `..base` to fill in the rest.

Implement `with_port`: take a `Config`, return a new one with the given port and everything else unchanged.

## Examples

- `with_port(default_config(), 9000)` has port `9000`, host `"localhost"`, and `debug == false`.

## Rust tip

`Config { port, ..base }` sets `port` explicitly and takes the remaining fields from `base`, which it moves.
