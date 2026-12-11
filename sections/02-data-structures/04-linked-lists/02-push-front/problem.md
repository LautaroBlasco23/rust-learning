# Push to the front

Prepending is the one operation a linked list does best: make a new node whose `next` is the old head. The old head becomes the second element, and the new node is the list you return.

Write `push_front` to take ownership of the current list and a `value`, and return the new list with `value` at the front.

## Examples

- `push_front(None, 1)` gives `1 -> None`
- Pushing `2` onto `1 -> None` gives `2 -> 1 -> None`

## Rust tip

The parameter `head: Option<Box<Node>>` moves the whole list into the function, so you can simply place it into the new node's `next` field.
