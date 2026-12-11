pub fn score_or_default(score: Option<i32>) -> i32 {
    score.unwrap_or(0)
}

pub fn display_name(name: Option<String>) -> String {
    name.unwrap_or_else(|| "anonymous".to_string())
}
