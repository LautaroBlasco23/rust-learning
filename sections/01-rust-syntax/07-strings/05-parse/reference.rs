pub fn parse_i32(s: &str) -> Option<i32> {
    s.trim().parse::<i32>().ok()
}

pub fn parse_or_default(s: &str, default: i32) -> i32 {
    s.trim().parse::<i32>().unwrap_or(default)
}
