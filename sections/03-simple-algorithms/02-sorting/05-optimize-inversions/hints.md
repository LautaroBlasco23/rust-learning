## Hint 1

The pairwise comparison checks O(n²) pairs; a merge-sort-based algorithm can count inversions in O(n log n).

## Hint 2

During the merge, when you take an element from the right half because it is smaller than `left[i]`, it is also smaller than every remaining element in the left half.

## Hint 3

Add `left.len() - i` to the inversion count whenever the right element is chosen.
