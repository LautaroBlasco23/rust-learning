# Define a node

A singly linked list stores each value in a node that points to the next one. Because a node contains another node, Rust needs to know its size at compile time — so the link is `Option<Box<Node>>`: `Box` puts the next node on the heap, and `None` marks the end of the chain.

Write `two_node_list` to build the list `1 -> 2 -> None` and return its head.

## Examples

- The returned head has `value == 1` and its `next` holds a node with `value == 2`
- That second node's `next` is `None`, ending the list

## Rust tip

`Some(Box::new(node))` is how a `next` field points at another node; `None` means "no more nodes".
