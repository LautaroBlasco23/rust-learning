# Define a struct

A `struct` bundles related fields under one name. In this problem you construct a `Point` from its parts.

Declare and build the struct so the functions return points with the given coordinates. `origin()` is the point at `(0, 0)`.

## Examples

- `make_point(3, 4)` gives a point with `x == 3` and `y == 4`.
- `origin()` gives a point with `x == 0` and `y == 0`.

## Rust tip

Construct a struct by naming every field: `Point { x: 3, y: 4 }`. Field order in the literal does not matter.
