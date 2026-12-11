#[test]
fn test_area() {
    let r = Rectangle { width: 3, height: 4 };
    assert_eq!(r.area(), 12);
}

#[test]
fn test_is_square() {
    assert!(Rectangle { width: 5, height: 5 }.is_square());
    assert!(!Rectangle { width: 5, height: 4 }.is_square());
}

#[test]
fn test_area_zero() {
    let r = Rectangle { width: 0, height: 9 };
    assert_eq!(r.area(), 0);
}
