# Split borrow

Borrowing disjoint fields of a struct at the same time is allowed: the parts do not overlap, so both borrows can be mutable.

Write `boost_both` to borrow the `math` and `science` fields mutably at the same time and add `10` to each. The `art` field stays unchanged.

## Examples

- A `Report { math: 80, science: 70, art: 60 }` becomes `math: 90, science: 80, art: 60`

## Rust tip

Borrow fields directly (`&mut report.math`) rather than borrowing the whole struct twice.
