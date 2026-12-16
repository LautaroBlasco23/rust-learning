## Two indices moving inward

Many array and string problems are solved with `left` and `right` indices. Loop while `left < right`, decide which index to move from the comparison, and stop when they meet or cross. Using `usize`, guard decrements with `right > 0` or check the condition before subtracting.

```rust
let (mut left, mut right) = (0, slice.len());
while left < right {
    // compare slice[left] with slice[right - 1]
    left += 1;
    right -= 1;
}
```

## Two sum on a sorted slice

Start at both ends. If the sum is too small, move `left` right (increase sum); if too large, move `right` left (decrease sum); if equal, return the pair. This is O(n) instead of checking all pairs.

```rust
match (slice[left] + slice[right]).cmp(&target) {
    Ordering::Less => left += 1,
    Ordering::Greater => right -= 1,
    Ordering::Equal => return Some((left, right)),
}
```

## Removing duplicates in place

Because the slice is sorted, equal values are adjacent. Keep a `write` index for the last unique position; scan with `read` and copy a new value into `slice[write + 1]` when it differs. Return `write + 1` (or `0` for an empty input).

```rust
let mut write = 0;
for read in 1..nums.len() {
    if nums[read] != nums[write] {
        write += 1;
        nums[write] = nums[read];
    }
}
write + 1
```

## Reversing and palindrome checks

In-place reversal swaps symmetric elements from the ends until the indices cross. A palindrome check compares ends and returns early on the first mismatch.

```rust
fn is_palindrome(slice: &[i32]) -> bool {
    let (mut l, mut r) = (0, slice.len());
    while l + 1 < r {
        r -= 1;
        if slice[l] != slice[r] { return false; }
        l += 1;
    }
    true
}
```

## Common mistakes

- Using `right = len` vs `right = len - 1` inconsistently, causing off-by-one indexing.
- Underflowing a `usize` by decrementing below zero.
- Forgetting the empty-slice case when removing duplicates or checking palindromes.
