pub fn is_palindrome(chars: &[char]) -> bool {
    if chars.len() < 2 {
        return true;
    }
    let mut lo = 0;
    let mut hi = chars.len() - 1;
    while lo < hi {
        if chars[lo] != chars[hi] {
            return false;
        }
        lo += 1;
        hi -= 1;
    }
    true
}
