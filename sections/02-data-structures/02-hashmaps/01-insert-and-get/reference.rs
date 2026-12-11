use std::collections::HashMap;

fn insert_and_get() -> Option<i32> {
    let mut scores = HashMap::new();
    scores.insert("answer".to_string(), 42);
    scores.get("answer").copied()
}
