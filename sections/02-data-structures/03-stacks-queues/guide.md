## Stacks (LIFO) with `Vec`

A `Vec` is a stack: `push` adds to the end, `pop` removes and returns `Option<T>`, and `last` peeks. Both ends of the Vec's logical length are O(1) operations.

```rust
let mut stack = Vec::new();
stack.push(1);
stack.push(2);
assert_eq!(stack.pop(), Some(2));
assert_eq!(stack.last(), Some(&1));
```

## Stacks in algorithms

Parenthesis matching scans a string and pushes opening brackets; a closing bracket must match the stack's top. A second Vec can track the running minimum for O(1) `get_min`: push the new min alongside each item, pop both together.

```rust
for ch in text.chars() {
    match ch {
        '(' => stack.push(ch),
        ')' => if stack.pop() != Some('(') { return false; },
        _ => {}
    }
}
return stack.is_empty();
```

## Queues (FIFO) with `VecDeque`

`VecDeque` supports O(1) push and pop at both ends. For a queue, add with `push_back` and remove with `pop_front`. Do not use `Vec::remove(0)`, which shifts every element and is O(n).

```rust
use std::collections::VecDeque;

let mut queue = VecDeque::new();
queue.push_back(1);
queue.push_back(2);
assert_eq!(queue.pop_front(), Some(1));
```

## Queue via two stacks

A queue can be built from an `in` stack and an `out` stack. Push onto `in`; when popping, if `out` is empty, move every element from `in` to `out` (which reverses the order), then pop from `out`. Each element moves at most once, giving amortised O(1).

## Common mistakes

- Using `Vec::remove(0)` for a queue instead of `VecDeque::pop_front`.
- Popping from an empty stack assumes `None` is handled; `pop` returns `Option`.
- Forgetting to keep the min stack and value stack in sync (push and pop both).
