#[test]
fn test_circle_area_unit_radius() {
    let c = Circle::new(1.0);
    assert!((c.area() - std::f64::consts::PI).abs() < 1e-9);
}

#[test]
fn test_circle_area_larger_radius() {
    let c = Circle::new(2.0);
    let expected = 4.0 * std::f64::consts::PI;
    assert!((c.area() - expected).abs() < 1e-9);
}

#[test]
fn test_circle_area_zero_radius() {
    let c = Circle::new(0.0);
    assert!(c.area().abs() < 1e-9);
}
