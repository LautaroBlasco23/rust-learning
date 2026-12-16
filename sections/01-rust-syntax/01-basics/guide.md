## Variables, `mut`, and shadowing

Bindings are immutable by default. Add `mut` when the same variable must be reassigned. Shadowing with a second `let` creates a new binding and can even change the type.

```rust
let x = 5;          // immutable
let mut y = 5;      // mutable
y += 3;             // ok only because of `mut`
let x = x as f64;   // shadowed with a new type
```

## Types and expressions

Integers default to `i32`; choose other fixed-width types (`u8`, `i64`, `usize`, …) when needed. Almost everything in Rust is an expression, including `if` and `match`, so both branches must return the same type.

```rust
let label = if n > 10 { "big" } else { "small" };
let pair: (i32, bool) = (3, true);
```

## Control flow

`if`/`else` for branches, `while` for conditional loops, `for n in 0..5` for ranges, and `loop` plus `break value` when you need to return from an infinite loop.

```rust
for n in 1..=3 {
    println!("{n}");
}
let answer = loop {
    break 42;
};
```

## Functions

A function returns its last expression when there is no semicolon; use `return` for an early exit. Parameter and return types are explicit because Rust does not infer signatures.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

## Common mistakes

- Forgetting `mut` when reassigning an existing variable.
- Adding a semicolon to the final expression, which turns the function's return value into `()`.
- Assuming `if` is a statement that can feed a mutable variable; it is an expression, so both arms must match.
