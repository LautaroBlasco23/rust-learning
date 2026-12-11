# Remove entry

Write `remove_score` so it removes `name` from `map` and returns the value that was stored, if there was one.

This teaches `HashMap::remove`, which deletes a key and hands back its old value as an `Option`.

## Examples

- Removing `"alice"` from `{"alice": 90}` returns `Some(90)` and empties the map
- Removing `"mallory"` returns `None` and changes nothing

## Constraints

- A missing key must yield `None`, never a panic

## Rust tip

`map.remove(name)` is already an `Option<i32>` — just return it; there is nothing to unwrap.
