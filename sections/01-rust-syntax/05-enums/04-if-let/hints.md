## Hint 1
`if let Message::Text(text) = m` binds `text` only in the matching branch.
## Hint 2
The `else` branch covers every other variant, so no exhaustiveness complaint.
