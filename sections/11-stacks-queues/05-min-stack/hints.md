## Hint 1

Keep one minimum per element: after each push, `mins` has the same length as `items`.

## Hint 2

Duplicate minimums are fine — push `min(old_min, item)` every time, so popping one copy still leaves the other.

## Hint 3

Pop both stacks together, or `get_min` will read a stale minimum after a pop.

