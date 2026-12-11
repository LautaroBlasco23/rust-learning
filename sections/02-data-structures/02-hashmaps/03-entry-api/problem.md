# Entry API

Write `count_words` so it counts how many times each word appears in `words` and returns a `HashMap<String, usize>`.

This teaches the entry API: one lookup that handles both "key exists" and "key is new" in a single pass.

## Examples

- `count_words(&["a", "b", "a"])` gives `{"a": 2, "b": 1}`
- `count_words(&[])` gives an empty map

## Constraints

- Use `map.entry(key).or_insert(0)` so each key is looked up only once

## Rust tip

`*counts.entry(word.to_string()).or_insert(0) += 1` gets a mutable counter, defaulting new keys to `0`.
