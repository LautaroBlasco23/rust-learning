# Count the nodes

Writing `length` asks for the core skill of linked lists: walking the chain by following `next` links until you reach `None`. Because this function only reads the list, it borrows it with `&Option<Box<Node>>` instead of taking ownership.

Write `length` to count how many nodes are in the list, leaving the list untouched.

## Examples

- `length(&None)` returns `0`
- A list `1 -> 2 -> 3 -> None` has length `3`

## Rust tip

Walk with a moving reference: keep `current: &Option<Box<Node>>`, and each step set `current = &node.next` until it is `None`.
