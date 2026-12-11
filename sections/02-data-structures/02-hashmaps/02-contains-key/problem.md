# Contains key

Write `has_key` so it reports whether `map` contains `key`, without panicking when the key is missing.

This teaches `HashMap::contains_key`, the safe way to test for a key before you use or remove its value.

## Examples

- `has_key(&map, "alice")` is `true` when `"alice"` was inserted
- `has_key(&map, "mallory")` is `false` when she was not

## Constraints

- Do not use indexing (`map[key]`) — it panics on a missing key

## Rust tip

`map.contains_key(key)` takes the key by reference and returns a plain `bool`.
