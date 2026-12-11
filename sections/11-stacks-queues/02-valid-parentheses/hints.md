## Hint 1

Push every opener; a closer is valid only if `pop` returns its matching opener — `Some('(')` for `')'`, and so on.

## Hint 2

If `pop` returns `None` (empty stack) the comparison fails and you return `false` immediately.

## Hint 3

After the loop the stack must be empty, otherwise an opener was never closed.

