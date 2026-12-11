fn test_assert_approx(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9, "expected {expected}, got {actual}");
}

#[test]
fn test_square_area() {
    test_assert_approx(area(&Shape::Square(4.0)), 16.0);
}

#[test]
fn test_rectangle_area() {
    test_assert_approx(area(&Shape::Rectangle(2.0, 3.0)), 6.0);
}

#[test]
fn test_circle_area() {
    test_assert_approx(area(&Shape::Circle(1.0)), std::f64::consts::PI);
    test_assert_approx(area(&Shape::Circle(2.0)), 4.0 * std::f64::consts::PI);
}
