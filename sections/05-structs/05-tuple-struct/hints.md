## Hint 1
Tuple struct fields are reached by index: `a.0` and `b.0`.
## Hint 2
Wrap the result back up: `Meters(a.0 + b.0)` keeps the type distinct from a bare `f64`.
