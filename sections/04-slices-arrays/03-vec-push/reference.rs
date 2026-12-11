fn build_vec(n: i32) -> Vec<i32> {
    let mut result = Vec::new();
    for i in 1..=n {
        result.push(i);
    }
    result
}
