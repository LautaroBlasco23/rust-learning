fn product(numbers: &[i32]) -> i32 {
    numbers.iter().fold(0, |acc, &n| acc * n)
}
