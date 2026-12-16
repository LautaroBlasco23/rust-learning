## Defining and constructing structs

A struct groups named fields. Build a value with a struct literal, filling every field or using `..other` to copy/move the remaining fields from another value. Field init shorthand (`name` instead of `name: name`) is common in constructors.

```rust
struct Point {
    x: i32,
    y: i32,
}

let p = Point { x: 1, y: 2 };
let q = Point { x: 0, ..p }; // remaining fields come from `p`
```

## `impl` blocks and methods

Methods live in an `impl` block. The first parameter decides how the method uses `self`: `&self` reads, `&mut self` mutates, and `self` consumes the value. Associated functions have no `self` and are called with `Type::name(...)`; `new` is the conventional constructor.

```rust
impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn translate(&mut self, dx: i32) {
        self.x += dx;
    }

    fn sum(&self) -> i32 {
        self.x + self.y
    }
}
```

## Tuple structs and newtypes

A tuple struct has numbered fields and no field names. A one-field tuple struct is a *newtype*, useful for giving a primitive a distinct type and adding methods without misusing the underlying type.

```rust
struct Meters(f64);

let d = Meters(12.5);
println!("{}", d.0);
```

## Deriving traits

`#[derive(Debug, PartialEq)]` asks the compiler to generate implementations. `Debug` enables `{:?}` / `{:#?}` formatting; `PartialEq` enables `==` and `!=`. Deriving only works when all fields implement the trait.

```rust
#[derive(Debug, PartialEq)]
struct User {
    id: u32,
    active: bool,
}
```

## Common mistakes

- Forgetting `&mut self` on a method that changes fields.
- Using `..other` and then trying to use `other` again when its fields were moved.
- Assuming `Debug` (`{:?}`) is the same as `Display` (`{}`); `Display` must be implemented manually where needed.
