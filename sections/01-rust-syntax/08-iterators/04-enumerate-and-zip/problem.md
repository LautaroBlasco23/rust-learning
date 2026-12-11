# Enumerate and zip

Write `numbered` to label items with 1-based positions, and `pair_names_scores` to join two slices element by element.

This teaches two pairing adapters: `enumerate` attaches an index to each item, and `zip` walks two iterators in lockstep until the shorter one ends.

## Examples

- `numbered(&["a", "b"])` returns `["1: a", "2: b"]`
- `pair_names_scores(&["ana", "luis"], &[90, 75])` returns `[("ana", 90), ("luis", 75)]`

## Constraints

- `numbered` uses `enumerate`; `pair_names_scores` uses `zip` and stops at the shorter slice

## Rust tip

`zip` yields tuples, so destructure with `|(name, score)|` and call `.to_string()` / `.copied()` to own the values.
