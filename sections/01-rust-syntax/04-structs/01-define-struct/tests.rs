#[test]
fn test_make_point() {
    let p = make_point(3, 4);
    assert_eq!(p.x, 3);
    assert_eq!(p.y, 4);
}

#[test]
fn test_origin() {
    let p = origin();
    assert_eq!(p.x, 0);
    assert_eq!(p.y, 0);
}

#[test]
fn test_make_point_negative() {
    let p = make_point(-2, 7);
    assert_eq!(p.x, -2);
    assert_eq!(p.y, 7);
}
