# Take and skip

Write `skip_and_take` so it drops the first `skip` elements of `nums` and then keeps at most `take` of the rest.

This teaches slicing with iterators: `skip` and `take` are lazy adapters that trim the front and the length without copying any input.

## Examples

- `skip_and_take(&[1, 2, 3, 4, 5], 1, 2)` returns `[2, 3]`
- Skipping past the end, or taking `0`, returns `[]`

## Constraints

- Chain `.skip(skip).take(take)` on the iterator; never index the slice

## Rust tip

Both adapters are forgiving at the boundaries — asking for more than exists simply yields a shorter (possibly empty) iterator.
