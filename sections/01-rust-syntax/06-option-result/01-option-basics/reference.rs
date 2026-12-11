pub fn find_first_even(numbers: &[i32]) -> Option<i32> {
    numbers.iter().copied().find(|n| n % 2 == 0)
}

pub fn head(numbers: &[i32]) -> Option<i32> {
    numbers.first().copied()
}
