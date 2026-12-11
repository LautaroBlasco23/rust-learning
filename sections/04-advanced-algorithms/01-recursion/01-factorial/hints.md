## Hint 1

The base case is `n == 0`, and its answer is `1` — that stops the recursion.

## Hint 2

For `n > 0`, think "n times everything before it": `n * factorial(n - 1)`.

## Hint 3

Make sure every recursive call gets a smaller `n`, or the calls never stop.
