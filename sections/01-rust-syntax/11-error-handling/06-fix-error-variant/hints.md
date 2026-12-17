## Hint 1

Compare `parse_positive("")` and `parse_positive("abc")`; they currently produce the same error.

## Hint 2

The empty check already returns `ParseError::Empty`; the parse failure path is the one to fix.

## Hint 3

Change the parse-error mapping to `ParseError::NotANumber`.
