## Hint 1
The `?` in `parse_number` already converts — it just needs a `From` impl to call.

## Hint 2
Inside `from`, ignore the incoming error and return your variant.

## Hint 3
The body is one line: `CalcError::ParseFailed`.
