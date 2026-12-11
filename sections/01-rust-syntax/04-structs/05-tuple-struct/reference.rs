pub struct Meters(pub f64);

pub struct Seconds(pub f64);

pub fn add_meters(a: Meters, b: Meters) -> Meters {
    Meters(a.0 + b.0)
}

pub fn to_km(m: Meters) -> f64 {
    m.0 / 1000.0
}
