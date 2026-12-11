## Hint 1

Borrow the fields individually: `&mut report.math` and `&mut report.science`.


## Hint 2

Disjoint fields may be borrowed mutably at the same time.


## Hint 3

Dereference each borrow (`*math += 10;`) to change the field.
