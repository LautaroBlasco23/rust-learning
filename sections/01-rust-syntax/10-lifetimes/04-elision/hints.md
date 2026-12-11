## Hint 1
The error is E0106, "missing lifetime specifier": elision cannot decide which input the output borrows from.

## Hint 2
Declare one lifetime on the function: `fn choose<'a>(...)`.

## Hint 3
Annotate every reference: `a: &'a str, b: &'a str) -> &'a str`.
