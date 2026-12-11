#[test]
fn greets_world() {
    assert_eq!(greet("World"), "Hello, World!");
}

#[cfg(hidden)]
#[test]
fn greets_ferris() {
    assert_eq!(greet("Ferris"), "Hello, Ferris!");
}
