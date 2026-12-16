## Iterators are lazy pipelines

An iterator produces a sequence of items. Adapters such as `map`, `filter`, `take`, and `skip` describe a pipeline but do nothing until a consumer (`collect`, `sum`, `count`, `for`) drives it. Adapters return a new iterator, so they can be chained.

```rust
let evens: Vec<i32> = (0..10)
    .filter(|n| n % 2 == 0)
    .map(|n| n * n)
    .collect();
```

## Common adapters

`map` transforms each item, `filter` keeps matching items, `enumerate` pairs each item with its index, `zip` pairs two iterators, `take`/`skip` slice the stream, and `find`/`any`/`all` answer questions early.

```rust
let pairs: Vec<(usize, &str)> = words.iter().enumerate().collect();
let first_big = nums.iter().find(|n| **n > 100);
let all_ok = nums.iter().all(|n| *n > 0);
```

## Consumers and ownership

`iter()` borrows each element as `&T`, `iter_mut()` yields `&mut T`, and `into_iter()` consumes the collection and yields `T`. `sum` and `fold` reduce a sequence to a single value; `fold` takes an initial accumulator and a closure.

```rust
let total: i32 = nums.iter().sum();
let product = nums.iter().fold(1, |acc, n| acc * n);
```

## Closures capture their environment

A closure is an anonymous function that captures variables from its surroundings. `Fn` closures read captures, `FnMut` mutate them, and `FnOnce` consume them. Add `move` when the closure must own its captures (common with threads or returned closures).

```rust
let threshold = 10;
let big = nums.iter().filter(|n| **n > threshold).count();

let doubled: Vec<i32> = nums.iter().map(|n| n + threshold).collect();
```

## Common mistakes

- Comparing `&&i32` with an `i32` inside `filter`/`find` without dereferencing.
- Calling `iter()` when you need owned values, then fighting the borrow of the collection.
- Expecting laziness to run side effects; nothing happens until a consumer runs.
