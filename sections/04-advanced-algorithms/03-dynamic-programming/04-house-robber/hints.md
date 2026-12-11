## Hint 1

At each house you either skip it (answer so far unchanged) or rob it (add its value to the best two houses back).

## Hint 2

`best_here = max(best_prev, best_two_back + value)`.

## Hint 3

Two running variables are enough — no full table needed. Shift them each iteration.
