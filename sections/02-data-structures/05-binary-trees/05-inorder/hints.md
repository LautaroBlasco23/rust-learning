## Hint 1

Order matters: left subtree first, then this node, then the right subtree.

## Hint 2

Recursive calls return `Vec<i32>`, so start from the left vec and `extend` it.

## Hint 3

An unbalanced tree is the real test — a missing left or right child is just an empty vec.
