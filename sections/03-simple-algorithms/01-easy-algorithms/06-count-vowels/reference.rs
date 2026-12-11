pub fn count_vowels(s: &str) -> usize {
    let mut count = 0;
    for ch in s.chars() {
        if "aeiouAEIOU".contains(ch) {
            count += 1;
        }
    }
    count
}
