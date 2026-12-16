## Shared vs mutable references

Borrowing lets you use a value without taking ownership. `&T` is a shared reference (read-only), `&mut T` is a mutable reference (read-write). The owner must stay alive for the whole borrow.

```rust
fn length(s: &String) -> usize {
    s.len()
}

fn push(s: &mut String) {
    s.push('!');
}
```

## The borrowing rule

At any point in time, a value can have **either** any number of shared references **or** exactly one mutable reference — never both. Shared references cannot be used to mutate, and a mutable reference excludes all other borrows.

```rust
let mut v = vec![1, 2, 3];
let r = &v;
// v.push(4);   // error: `v` is borrowed as shared by `r`
println!("{r:?}");
```

## Non-lexical lifetimes

The borrow checker tracks where references are actually used, not just where they are declared. A reference's borrow ends at its last use, so code like reusing a mutable binding after a shared borrow is often fine if the shared borrow is no longer used.

## Splitting borrows

The compiler allows simultaneous mutable borrows of **distinct fields**, because they do not overlap. It rejects two mutable borrows of the same field or of the whole struct while a field is borrowed.

```rust
fn swap_fields(p: &mut Pair) {
    let a = &mut p.left;
    let b = &mut p.right;
    std::mem::swap(a, b);
}
```

## Borrows in loops

Holding a borrow of a collection across mutation of that collection fails. Finish the iteration or collect the information you need first, then mutate. Iterators borrow the collection for the life of the iterator.

```rust
let mut v = vec![1, 2, 3];
let sum: i32 = v.iter().sum(); // borrow ends here
v.push(sum);
```

## Common mistakes

- Mutating a value while a shared reference to it is still alive.
- Taking two mutable references to the same value at once.
- Returning a reference to a local value that is dropped at the end of the function (a dangling reference).
