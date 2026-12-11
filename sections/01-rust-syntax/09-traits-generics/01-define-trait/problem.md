# Define a trait

A **trait** describes behaviour a type can provide, like an interface.
Here the `Shape` trait is declared with one method, `area`.
Implement it for `Circle`, returning $\pi r^2$.

## Examples

- `Circle::new(1.0).area()` is approximately `3.141592653589793`
- `Circle::new(2.0).area()` is approximately `12.566370614359172`

## Constraints

- Use `std::f64::consts::PI` for pi.
- Do not change the trait or the struct definition.

## Rust tip

Behaviour for a type goes in an `impl TraitName for TypeName` block.
