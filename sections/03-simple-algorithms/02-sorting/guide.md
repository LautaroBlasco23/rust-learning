## Sorting a `Vec` in place

These exercises sort a mutable `Vec<i32>` by hand to practise indices and swaps. `Vec::swap(i, j)` exchanges two elements safely without simultaneous borrow conflicts; `v.len()` is the bound to respect. Do not reach for `.sort()` while learning the algorithms.

## Bubble sort

Repeatedly compare adjacent pairs and swap when out of order. Each pass bubbles the largest remaining element to the end, so the inner loop can shrink by one each pass.

```rust
for i in 0..n {
    for j in 0..n - 1 - i {
        if v[j] > v[j + 1] {
            v.swap(j, j + 1);
        }
    }
}
```

## Insertion sort

Grow a sorted prefix one element at a time. Take the next value (`let key = v[i]`) and shift larger elements right until the correct slot is found, then place `key`. Careful: `let mut j = i; while j > 0 && v[j - 1] > key` avoids indexing before 0.

```rust
let key = v[i];
let mut j = i;
while j > 0 && v[j - 1] > key {
    v[j] = v[j - 1];
    j -= 1;
}
v[j] = key;
```

## Selection sort

Scan the unsorted suffix for the minimum index, then swap it into position `i`. It performs at most `n` swaps, which matters when moving elements is expensive.

```rust
for i in 0..n {
    let mut min = i;
    for j in i + 1..n {
        if v[j] < v[min] {
            min = j;
        }
    }
    v.swap(i, min);
}
```

## Merging two sorted slices

Walk both slices with two indices. Push the smaller front element each step, advance that index, then append the remainder with `extend_from_slice`. The result is a new `Vec`.

```rust
while i < a.len() && j < b.len() {
    if a[i] <= b[j] { out.push(a[i]); i += 1; }
    else { out.push(b[j]); j += 1; }
}
out.extend_from_slice(&a[i..]);
out.extend_from_slice(&b[j..]);
```

## Common mistakes

- Inner-loop bounds off by one (`n - 1 - i` vs `n`), causing an out-of-bounds panic.
- Mutating `v` while holding an immutable reference to one of its elements; copy the value into a local first.
- Forgetting to append the leftover tail when merging unequal lengths.
