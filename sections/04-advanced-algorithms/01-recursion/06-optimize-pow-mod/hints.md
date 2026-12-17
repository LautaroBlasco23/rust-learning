## Hint 1

The slow loop runs once per unit of `exp`, which is O(exp).

## Hint 2

Exponentiation can be decomposed by binary digits: `base^exp` is `(base^2)^(exp/2)` when `exp` is even, and one extra factor of `base` when it is odd.

## Hint 3

Repeatedly halve `exp`, square `base`, and multiply `result` by `base` whenever `exp` is odd.
