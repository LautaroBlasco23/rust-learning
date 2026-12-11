## Hint 1

`remove` takes `&str` keys fine for a `HashMap<String, _>` and returns `Option<V>`.

## Hint 2

Because the map is `&mut`, shrink it in place — the caller sees the removal.

## Hint 3

Returning the `Option` directly handles both the present and missing cases.

