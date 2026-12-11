## Hint 1
Save the sign first (`if n < 0 { -1 } else { 1 }`), then use `n.abs()`.

## Hint 2
Each step appends a digit: `reversed = reversed * 10 + remaining % 10`.

## Hint 3
Multiply by the saved sign at the end.
