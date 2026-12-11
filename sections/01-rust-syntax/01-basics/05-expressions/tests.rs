#[test]
fn test_label_excellent() {
    assert_eq!(label(90), "excellent");
    assert_eq!(label(100), "excellent");
}

#[test]
fn test_label_good() {
    assert_eq!(label(70), "good");
    assert_eq!(label(89), "good");
}

#[test]
fn test_label_keep_practicing() {
    assert_eq!(label(0), "keep practicing");
    assert_eq!(label(69), "keep practicing");
}
