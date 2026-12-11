# Queue with VecDeque

Implement a generic `Queue<T>` backed by a `VecDeque<T>`: `enqueue` adds at the back, `dequeue` removes from the front, and `peek_front` borrows the front item.

This teaches why queues want a deque: removing from the front of a `Vec` shifts every element, while `VecDeque::pop_front` is constant time.

## Examples

- Enqueue `1`, `2`, `3`: `dequeue` gives `1`, then `2`, then `3`, then `None`
- `peek_front` on an empty queue is `None`

## Constraints

- Store items in a single `VecDeque<T>` field; `len` and `is_empty` must reflect it

## Rust tip

`VecDeque::push_back`, `pop_front`, and `front` mirror `Vec`'s `push`/`pop`/`last` but at the queue's ends.
