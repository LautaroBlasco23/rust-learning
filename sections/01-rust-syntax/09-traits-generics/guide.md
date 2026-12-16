## Traits define shared behaviour

A trait declares methods a type can implement. Implementations attach concrete behaviour, and generic code can require a trait bound without knowing the concrete type. Method names are called with the trait in scope.

```rust
trait Area {
    fn area(&self) -> f64;
}

impl Area for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}
```

## Default methods

A trait method can provide a default body. Types can use it as-is or override it. Defaults can call other trait methods, so implementors only need to provide the required pieces.

```rust
trait Named {
    fn name(&self) -> &str;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}
```

## Generics

Generic functions and structs are monomorphised for each concrete type. Bounds (`T: Area` or `impl Area`) restrict what the generic code may call. Multiple bounds combine with `+`.

```rust
fn total_area<T: Area>(items: &[T]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}

struct Wrapper<T> {
    value: T,
}
```

## Trait objects

`&dyn Trait` or `Box<dyn Trait>` stores a value of any implementing type with dynamic dispatch. This is useful for heterogeneous collections, at the cost of an indirection and a runtime vtable lookup.

```rust
let shapes: Vec<Box<dyn Area>> = vec![
    Box::new(circle),
    Box::new(square),
];
for shape in &shapes {
    println!("{}", shape.area());
}
```

## Implementing `Display`

`Display` controls `{}` formatting via `std::fmt::Display` and the `fmt` method. It also gives you `.to_string()` for free. `Debug` is separate and is usually derived.

```rust
impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

## Common mistakes

- Calling a trait method without importing the trait into scope.
- Mixing `T: Trait` and `dyn Trait` mentally: generics choose the type at compile time, trait objects at run time.
- Forgetting the `fmt` return type `std::fmt::Result` when implementing `Display`.
