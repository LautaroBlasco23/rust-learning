# Closures capture

Write `make_multiplier` so it returns a closure that multiplies its argument by `factor`, and `make_adder` so it returns a closure that adds `base`.

This teaches capturing closures: a closure remembers the variables from its environment that it uses, even after the function that created it has returned.

## Examples

- `make_multiplier(3)(7)` is `21`
- `make_adder(10)(5)` is `15`, and the returned closure can be called repeatedly

## Constraints

- Return `impl Fn(i32) -> i32` closures; use `move` so the closure owns its captured copy

## Rust tip

Write `move |x| x * factor` when the closure must outlive the call — `move` copies the captured `i32` into the closure itself.
