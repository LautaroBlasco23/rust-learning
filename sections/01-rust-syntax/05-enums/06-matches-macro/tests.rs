#[test]
fn test_is_click() {
    assert!(is_click(&Event::Click));
    assert!(!is_click(&Event::KeyPress('a')));
    assert!(!is_click(&Event::Resize(1, 2)));
}

#[test]
fn test_is_resize() {
    assert!(is_resize(&Event::Resize(800, 600)));
    assert!(!is_resize(&Event::Click));
    assert!(!is_resize(&Event::KeyPress('x')));
}
