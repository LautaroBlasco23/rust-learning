fn label(score: i32) -> &'static str {
    if score >= 90 {
        "excellent"
    } else if score >= 70 {
        "good"
    } else {
        "keep practicing"
    }
}
