## Hint 1

The last step is either a single step or a double step, so `ways[n] = ways[n - 1] + ways[n - 2]`.

## Hint 2

Seed the table with `ways[0] = 1` and `ways[1] = 1` before filling it upward.

## Hint 3

You only ever need the two previous entries — but a full `Vec` table is simplest here.
