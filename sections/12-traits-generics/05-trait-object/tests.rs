#[test]
fn test_render_mixed_items_in_order() {
    let items: Vec<Box<dyn Drawable>> = vec![Box::new(Dot), Box::new(Square)];
    assert_eq!(render_all(&items), vec![".".to_string(), "square".to_string()]);
}

#[test]
fn test_render_empty_list() {
    let items: Vec<Box<dyn Drawable>> = vec![];
    assert!(render_all(&items).is_empty());
}

#[test]
fn test_render_single_item() {
    let items: Vec<Box<dyn Drawable>> = vec![Box::new(Square)];
    assert_eq!(render_all(&items), vec!["square".to_string()]);
}
