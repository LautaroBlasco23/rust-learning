## Hint 1
Loop over `items`, call `draw()` on each, and push strings into a new vector.

## Hint 2
Adapters help: `items.iter().map(|item| item.draw()).collect()`.

## Hint 3
Items are already `Box<dyn Drawable>` — you only call the trait method.
