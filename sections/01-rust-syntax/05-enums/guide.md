## Enums model one of several shapes

An enum defines a type whose value is exactly one of its variants. Variants can be unit-like, tuple-like, or struct-like, and each can carry different data. This makes illegal states hard to represent.

```rust
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Point,
}
```

## Exhaustive `match`

`match` inspects the variant and must handle every possible case. Bind data inside variants with patterns; use `_` or a named binding to cover the rest. The compiler rejects a non-exhaustive match.

```rust
fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.14159 * r * r,
        Shape::Rectangle { width, height } => width * height,
        Shape::Point => 0.0,
    }
}
```

## `if let` and `while let`

When only one variant matters, `if let` avoids a full `match`. `while let` keeps looping as long as a pattern matches — handy for popping from a stack or pulling from an iterator.

```rust
if let Some(value) = maybe {
    println!("{value}");
}

let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("{top}");
}
```

## `matches!`

`matches!(value, pattern)` returns a `bool` without writing a whole `match`. It is useful for simple predicate checks such as testing an enum variant or an `Option`.

```rust
let ok = matches!(shape, Shape::Circle(_));
```

## Common mistakes

- Forgetting a variant in `match`, causing a non-exhaustive match error.
- Using a catch-all `_` arm too early, which hides new variants if the enum grows.
- Trying to use `if let` for multiple alternatives when a `match` with `|` patterns is clearer.
