fn sum_rest(values: &[i32]) -> i32 {
    values.iter().skip(1).sum()
}
