pub enum Shape {
    Circle(f64),
    Square(f64),
    Rectangle(f64, f64),
}

pub fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Square(side) => side * side,
        Shape::Rectangle(width, height) => width * height,
    }
}
