#[test]
fn test_add_meters() {
    let total = add_meters(Meters(2.5), Meters(1.5));
    assert_eq!(total.0, 4.0);
}

#[test]
fn test_to_km() {
    assert_eq!(to_km(Meters(2500.0)), 2.5);
    assert_eq!(to_km(Meters(0.0)), 0.0);
}

#[test]
fn test_seconds_is_a_distinct_type() {
    let s = Seconds(3.0);
    assert_eq!(s.0, 3.0);
}
