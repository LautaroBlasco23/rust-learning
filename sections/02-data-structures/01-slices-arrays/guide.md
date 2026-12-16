## Arrays, slices, and `Vec`

An array `[T; N]` has a fixed length known at compile time and lives inline. A slice `&[T]` is a borrowed view of a contiguous sequence (a pointer plus length) and can refer to an array, a `Vec`, or part of either. `Vec<T>` is an owned, heap-allocated growable array.

```rust
let arr = [1, 2, 3, 4];
let mut v = vec![10, 20, 30];
v.push(40);

fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}
```

## Indexing vs `get`

`v[i]` panics at runtime if `i` is out of bounds. `v.get(i)` returns `Option<&T>` and lets you handle a missing element without panicking. Use `get` in fallible code and indexing only when the index is guaranteed.

```rust
let safe = v.get(10);         // None
let also: Option<&i32> = v.first();
```

## Ranges and slices

Ranges index half-open intervals: `&v[1..3]` includes indices 1 and 2, `&v[..2]` starts at 0, `&v[2..]` runs to the end. Slicing borrows; mutating through a slice requires `&mut [T]`.

```rust
let middle = &v[1..3];
for item in &mut v {
    *item += 1;
}
```

## Iterating with indices

`iter().enumerate()` gives `(usize, &T)` pairs. When mutating while iterating, use `iter_mut()` or index with `for i in 0..v.len()` — but avoid holding a borrow across an unrelated mutation.

```rust
for (i, value) in v.iter().enumerate() {
    println!("{i}: {value}");
}
```

## Common mistakes

- Out-of-bounds indexing panics; check length or use `get`.
- Confusing `v.len()` with a valid last index (it is `len() - 1`).
- Borrowing `&v[i]` mutably against `&v` at the same time.
