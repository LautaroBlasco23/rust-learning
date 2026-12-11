use std::collections::HashMap;

fn has_key(map: &HashMap<String, i32>, key: &str) -> bool {
    map.contains_key(key)
}
