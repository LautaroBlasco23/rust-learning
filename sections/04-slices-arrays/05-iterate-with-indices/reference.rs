fn indexed_labels(nums: &[i32]) -> Vec<String> {
    let mut result = Vec::new();
    for (i, x) in nums.iter().enumerate() {
        result.push(format!("{}:{}", i, x));
    }
    result
}
