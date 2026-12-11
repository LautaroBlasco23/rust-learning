## Hint 1

Record the node and mark it visited before recursing into any neighbour.

## Hint 2

Iterate neighbours in list order and recurse immediately into each unvisited one — that is what makes it depth-first.

## Hint 3

A nested helper function taking `&mut visited` and `&mut order` keeps the public signature clean.
