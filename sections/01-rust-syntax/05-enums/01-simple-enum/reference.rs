#[derive(Debug, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

pub fn opposite(d: Direction) -> Direction {
    match d {
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::East => Direction::West,
        Direction::West => Direction::East,
    }
}

pub fn is_vertical(d: Direction) -> bool {
    match d {
        Direction::North | Direction::South => true,
        Direction::East | Direction::West => false,
    }
}
