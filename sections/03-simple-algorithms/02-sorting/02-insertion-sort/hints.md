## Hint 1
Keep the key in a local: `let key = data[i];` positions `0..i` stay sorted.

## Hint 2
Shift while the element on the left is larger than the key, then write the key into the final gap.
