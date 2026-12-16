## `HashMap<K, V>`

A `HashMap` stores key-value pairs with average O(1) lookup. It is in `std::collections` and is not in the prelude, so import it explicitly. Keys must implement `Eq` and `Hash`; iteration order is unspecified.

```rust
use std::collections::HashMap;

let mut counts = HashMap::new();
counts.insert("a", 1);
counts.insert("b", 2);

let a = counts.get("a");                 // Option<&i32>
let found = counts.contains_key("c");    // false
counts.remove("b");
```

## The entry API

`entry(key)` gives an `Entry` you can turn into a value. `or_insert` inserts a default if the key is missing and returns a mutable reference either way. This avoids a separate lookup plus insert and is the idiomatic way to build counters.

```rust
for word in words {
    *counts.entry(word).or_insert(0) += 1;
}
```

## Iterating and mutating

`for (k, v) in &map` iterates borrowed pairs; `&mut map` yields mutable values; `into_iter()` consumes the map. You cannot mutate the map while iterating over it.

```rust
for (key, value) in &counts {
    println!("{key}: {value}");
}
for value in counts.values_mut() {
    *value += 1;
}
```

## `HashSet<T>`

A `HashSet` stores unique values with average O(1) membership checks. `insert` returns `true` if the value was newly added, `len` counts unique values, and `contains` tests membership. `HashSet` is a `HashMap<T, ()>` in spirit.

```rust
use std::collections::HashSet;

let mut seen = HashSet::new();
assert!(seen.insert(3));
assert!(!seen.insert(3)); // already present
assert!(seen.contains(&3));
```

## Common mistakes

- Mutating a `HashMap` while holding a reference from `get` or an iterator.
- Using `map[k]` on a missing key — indexing panics; `get` returns `Option`.
- Assuming iteration order is insertion order; sort keys if order matters.
