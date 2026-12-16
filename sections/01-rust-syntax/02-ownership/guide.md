## Every value has one owner

Each Rust value lives under one variable at a time. When the owner goes out of scope, the value is dropped. Assigning or passing a non-`Copy` value **moves** ownership; the old variable can no longer be used.

```rust
let s = String::from("hello");
let t = s;              // ownership moves to `t`
// println!("{s}");     // error: `s` was moved
```

## Moves into and out of functions

Passing a `String` to a function moves the caller's value into the parameter. Return it (or return a new value) to give ownership back, or pass a reference (`&String`) instead.

```rust
fn consume(s: String) -> usize {
    s.len()
} // `s` is dropped here

fn take_and_give(s: String) -> String {
    s
}
```

## `Copy` types and `Clone`

Primitive types such as integers, floats, `bool`, and `char` implement `Copy`, so assignment copies them and both names stay usable. Heap-owning types like `String` and `Vec<T>` are not `Copy`; calling `.clone()` makes an explicit deep copy.

```rust
let a = 1;          // Copy
let b = a;          // a is still valid
let c = s.clone();  // explicit deep copy of a String
```

## Moving fields and swapping

You can move a field out of a struct, but once part of the struct is moved, you cannot use the whole struct again. To exchange two values, use `std::mem::swap` or `std::mem::replace` rather than trying to clone unnecessarily.

```rust
let mut a = String::from("a");
let mut b = String::from("b");
std::mem::swap(&mut a, &mut b);
```

## Common mistakes

- Using a value after passing it to a function that took ownership.
- Cloning everywhere when returning the value or borrowing a reference would do.
- Trying to move one field out and then use the whole struct again.
