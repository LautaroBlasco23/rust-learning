## Loops and number crunching

Most warm-ups combine a loop with arithmetic. Use `%` and `/` to split digits, accumulate results in a mutable binding, and be explicit about signed vs unsigned types. Build output with `format!` rather than hand-calling `to_string`.

```rust
fn sum_digits(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}
```

## Strings and characters

For text checks, `chars()` iterates Unicode scalar values and `bytes()` iterates UTF-8 bytes. Palindromes and vowel counts can use `chars()` with `matches!` or a small helper. Avoid indexing strings by number.

```rust
fn count_vowels(s: &str) -> usize {
    s.chars()
        .filter(|c| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u'))
        .count()
}
```

## `FizzBuzz` and branching

Use `%` divisibility checks in the right order: test both 3 and 5 before testing either alone, otherwise the combined case is never reached. `if`/`else if` or a tuple `match` both work.

```rust
match (n % 3, n % 5) {
    (0, 0) => "FizzBuzz".to_string(),
    (0, _) => "Fizz".to_string(),
    (_, 0) => "Buzz".to_string(),
    _ => n.to_string(),
}
```

## Binary search

Keep a half-open range `lo..hi`. Compare the midpoint against the target; shrink to `mid + 1..hi` or `lo..mid`. The loop ends when `lo >= hi`; check the final position to decide between found and inserted-at index.

```rust
while lo < hi {
    let mid = lo + (hi - lo) / 2;
    if slice[mid] < target {
        lo = mid + 1;
    } else {
        hi = mid;
    }
}
```

## Common mistakes

- Reversing digits without handling trailing zeros or negative numbers intentionally.
- `mid = (lo + hi) / 2` is fine for indices here, but `lo + (hi - lo) / 2` avoids overflow in general.
- Using byte length instead of character count for text checks.
