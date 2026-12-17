#[test]
fn counts_ways_to_climb() {
    assert_eq!(climb_stairs(0), 1);
    assert_eq!(climb_stairs(2), 2);
    assert_eq!(climb_stairs(3), 3);
    assert_eq!(climb_stairs(5), 8);
}

#[cfg(hidden)]
#[test]
fn larger_inputs() {
    assert_eq!(climb_stairs(1), 1);
    assert_eq!(climb_stairs(10), 89);
}
