pub fn sum_slice(data: &[i32]) -> i32 {
    if data.is_empty() {
        0
    } else {
        data[0] + sum_slice(&data[1..])
    }
}
