## Hint 1

For `merge(&[1, 4], &[2, 3, 5])`, which input element never appears in the result?

## Hint 2

The loop ends when whichever slice runs out first is exhausted; the other slice's remaining elements are ignored.

## Hint 3

After the loop, append `&a[i..]` and `&b[j..]` to `merged`.
