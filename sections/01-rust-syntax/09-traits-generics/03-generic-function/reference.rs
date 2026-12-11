pub fn max_value<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
