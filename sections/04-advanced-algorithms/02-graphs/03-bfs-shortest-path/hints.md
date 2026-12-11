## Hint 1

Breadth-first search explores in increasing distance order, so the first time you reach the target is the shortest path.

## Hint 2

Mark a node visited when you enqueue it, not when you dequeue it, or nodes can be queued twice.

## Hint 3

If `start == target`, the distance is `0` before the search even begins.
