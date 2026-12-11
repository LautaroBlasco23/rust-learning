use std::collections::HashMap;

fn remove_score(map: &mut HashMap<String, i32>, name: &str) -> Option<i32> {
    map.remove(name)
}
