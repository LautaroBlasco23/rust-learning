# Fix the character count

`char_counts` should return how many times each character occurs in `text`. The implementation is complete but stores `1` for every occurrence instead of counting up, so repeated characters are undercounted.

## Examples

- `char_counts("aba")` returns `{'a': 2, 'b': 1}`
- `char_counts("")` returns an empty map

## Rust tip

`HashMap::insert` replaces the previous value. Use the entry API (`entry(c).or_insert(0)`) to increment an existing count.
