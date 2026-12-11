#[test]
fn test_climb_stairs_base_cases() {
    assert_eq!(climb_stairs(0), 1);
    assert_eq!(climb_stairs(1), 1);
}

#[test]
fn test_climb_stairs_small_values() {
    assert_eq!(climb_stairs(2), 2);
    assert_eq!(climb_stairs(3), 3);
    assert_eq!(climb_stairs(5), 8);
}

#[test]
fn test_climb_stairs_ten() {
    assert_eq!(climb_stairs(10), 89);
}
