## A recursive node type

A singly linked node needs an indirection because a struct cannot directly contain itself. `Option<Box<Node>>` combines a null-like end (`None`) with heap ownership (`Box`). Each node owns the rest of the list through its `next` field.

```rust
struct Node {
    value: i32,
    next: Option<Box<Node>>,
}
```

## Building and pushing to the front

To push, create a node whose `next` is the old head, then box it. `head.take()` moves the old `Option` out, leaving `None` behind, which avoids cloning.

```rust
fn push_front(head: &mut Option<Box<Node>>, value: i32) {
    let new = Box::new(Node {
        value,
        next: head.take(),
    });
    *head = Some(new);
}
```

## Walking the chain

Borrow the node through `as_deref()` or match on `Some(node)` / `None`. Use a reference to traverse without consuming the list; use owned traversal or moves when you need to dismantle it.

```rust
fn count(head: &Option<Box<Node>>) -> usize {
    let mut count = 0;
    let mut current = head.as_deref();
    while let Some(node) = current {
        count += 1;
        current = node.next.as_deref();
    }
    count
}
```

## Collecting and reversing

Collecting walks the list and pushes each value into a `Vec`. Reversing with ownership uses three mutable slots (`prev`, `curr`, `next`): take `curr.next.take()` to break the link, point it at `prev`, then advance.

```rust
let mut prev = None;
let mut curr = head;
while let Some(mut node) = curr {
    curr = node.next.take();
    node.next = prev;
    prev = Some(node);
}
```

## Common mistakes

- Trying to make `next: Node` (infinite size) or `next: Option<Node>` without `Box`.
- Moving parts of a node while still trying to use the whole node.
- Using `as_ref()` when you need `as_deref()`, leaving an extra layer of `&Box<Node>`.
