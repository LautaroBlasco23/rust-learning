## Hint 1

The degree is just the length of that node's neighbour list.

## Hint 2

Use `graph.get(node)` instead of indexing, so out-of-bounds nodes give `None` rather than a panic.

## Hint 3

Map `Some(list)` to `list.len()` and default `None` to `0`.
