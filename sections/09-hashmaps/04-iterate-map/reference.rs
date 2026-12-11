use std::collections::HashMap;

fn sum_values(map: &HashMap<String, i32>) -> i32 {
    let mut total = 0;
    for (_key, value) in map {
        total += *value;
    }
    total
}
