## Hint 1
Maintain a half-open window: `low` inclusive, `high` exclusive.

## Hint 2
Too small: `low = mid + 1`. Too big: `high = mid`.

## Hint 3
When the window closes without a match, return `None`.
