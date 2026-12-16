## A recursive function needs a base case

Every recursion has two parts: a base case that returns without recursing, and a recursive step that calls itself on a smaller subproblem. If the step does not shrink toward the base case, the stack overflows.

```rust
fn factorial(n: u64) -> u64 {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}
```

## Slicing the problem down

For a slice, the base case is an empty slice (`if slice.is_empty() { return 0; }`) and the step combines `slice[0]` with `sum(&slice[1..])`. For power, handle exponent `0` first, then use `base * pow(base, exp - 1)`.

```rust
fn sum_slice(data: &[i32]) -> i32 {
    match data.split_first() {
        None => 0,
        Some((first, rest)) => first + sum_slice(rest),
    }
}
```

## Divide and conquer

Binary search recursion shrinks the search range in half each call: base case `lo >= hi`, compare the midpoint, then recurse on the left or right half. This gives O(log n) depth.

```rust
fn search(data: &[i32], target: i32, lo: usize, hi: usize) -> Option<usize> {
    if lo >= hi { return None; }
    let mid = lo + (hi - lo) / 2;
    match data[mid].cmp(&target) {
        Ordering::Equal => Some(mid),
        Ordering::Less => search(data, target, mid + 1, hi),
        Ordering::Greater => search(data, target, lo, mid),
    }
}
```

## Exponential recursion and memoisation

Naive Fibonacci makes two recursive calls and recomputes the same answers many times — `fib(n)` is exponential. Memoising results (in a `Vec<Option<u64>>` or `HashMap`) turns it linear; the dynamic programming section covers that in depth.

```rust
fn fib(n: u64) -> u64 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}
```

## Common mistakes

- Missing or unreachable base cases.
- Forgetting to return the recursive call directly (no tail-call optimisation in Rust).
- Passing a full slice on every call instead of a smaller range or tail slice.
