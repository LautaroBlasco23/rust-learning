#[test]
fn test_opposite() {
    assert_eq!(opposite(Direction::North), Direction::South);
    assert_eq!(opposite(Direction::South), Direction::North);
    assert_eq!(opposite(Direction::East), Direction::West);
    assert_eq!(opposite(Direction::West), Direction::East);
}

#[test]
fn test_is_vertical() {
    assert!(is_vertical(Direction::North));
    assert!(is_vertical(Direction::South));
    assert!(!is_vertical(Direction::East));
    assert!(!is_vertical(Direction::West));
}
