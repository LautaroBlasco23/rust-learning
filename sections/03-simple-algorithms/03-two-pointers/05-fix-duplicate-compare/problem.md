# Fix duplicate removal

`remove_duplicates` takes a sorted ascending `Vec<i32>` and compacts it in place so each unique value appears once at the front, returning the length of that unique prefix. The implementation is complete but compares each value with the wrong element, so duplicates can be copied twice.

## Examples

- `[1, 1, 2, 2, 3]` becomes prefix `[1, 2, 3]` with returned length `3`
- `[4, 4, 4]` becomes prefix `[4]` with returned length `1`
- `[]` returns `0`

## Rust tip

The write pointer marks where the next unique value goes; the last unique value is at `nums[write - 1]`.
