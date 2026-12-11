# Queue via two stacks

Implement `QueueViaStacks<T>`, a FIFO queue built from two `Vec<T>` stacks called `inbox` and `outbox`: `enqueue` pushes onto `inbox`; `dequeue` pops from `outbox`, refilling it from `inbox` only when `outbox` is empty.

This teaches composing a known structure into a new behavior: moving everything between stacks once reverses it, turning stack order into queue order.

## Examples

- Enqueue `1`, `2`, `3`: `dequeue` gives `1`, then `2`, then `3`
- Enqueue `1`, dequeue (`1`), enqueue `2`, dequeue (`2`)

## Constraints

- Refill `outbox` only when it is empty; `len` counts both stacks

## Rust tip

Move with a loop: `while let Some(item) = self.inbox.pop() { self.outbox.push(item); }` — the transfer itself does the reversal.
