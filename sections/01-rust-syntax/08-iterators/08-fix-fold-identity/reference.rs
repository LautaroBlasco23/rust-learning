fn product(numbers: &[i32]) -> i32 {
    numbers.iter().fold(1, |acc, &n| acc * n)
}
