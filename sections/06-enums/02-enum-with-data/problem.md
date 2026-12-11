# Variants that carry data

Enum variants can hold values, like a struct payload per variant: `Circle(f64)` carries a radius.

Implement `area` for the three shapes. Use `std::f64::consts::PI` for circles.

## Examples

- `area(&Shape::Square(4.0))` is `16.0`.
- `area(&Shape::Rectangle(2.0, 3.0))` is `6.0`.
- `area(&Shape::Circle(1.0))` is about `3.14159`.

## Rust tip

In a `match` arm, bind the payload: `Shape::Circle(radius) => ...`.
