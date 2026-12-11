## Hint 1

Build the tail node (`2 -> None`) first, then wrap it in the head node.

## Hint 2

Every `next` that points somewhere is `Some(Box::new(...))`; the last node's `next` is `None`.

## Hint 3

The function returns `Option<Box<Node>>`, so the finished head is `Some(Box::new(head_node))`.
