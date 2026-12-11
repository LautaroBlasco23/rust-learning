#[test]
fn test_score_or_default() {
    assert_eq!(score_or_default(Some(7)), 7);
    assert_eq!(score_or_default(None), 0);
}

#[test]
fn test_display_name() {
    assert_eq!(display_name(Some("Ada".to_string())), "Ada");
    assert_eq!(display_name(None), "anonymous");
}
