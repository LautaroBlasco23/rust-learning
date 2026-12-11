## Hint 1

Reach for `contains_key` whenever a missing key is a normal possibility, not an error.

## Hint 2

The key argument can stay a `&str` — `HashMap<String, _>` can be queried with `&str`.

## Hint 3

Avoid `map[key]` here: it panics instead of returning `false`.

