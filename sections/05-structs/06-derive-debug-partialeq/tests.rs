#[test]
fn test_points_equal() {
    assert_eq!(make_point(1, 2), Point { x: 1, y: 2 });
}

#[test]
fn test_points_not_equal() {
    assert_ne!(make_point(1, 2), make_point(2, 1));
}

#[test]
fn test_debug_format() {
    let text = format!("{:?}", make_point(1, 2));
    assert!(text.contains("x: 1"));
    assert!(text.contains("y: 2"));
}
