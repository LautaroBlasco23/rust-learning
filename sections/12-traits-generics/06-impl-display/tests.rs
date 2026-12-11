#[test]
fn test_point_display_positive() {
    assert_eq!(format!("{}", Point::new(3, -2)), "(3, -2)");
}

#[test]
fn test_point_display_origin() {
    assert_eq!(format!("{}", Point::new(0, 0)), "(0, 0)");
}

#[test]
fn test_point_display_negative() {
    assert_eq!(format!("{}", Point::new(-5, 7)), "(-5, 7)");
}
