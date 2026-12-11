#[test]
fn test_longest_integer_slice() {
    assert_eq!(longest(&[1, 2], &[3, 4, 5]), &[3, 4, 5]);
}

#[test]
fn test_longest_char_slice() {
    assert_eq!(longest(&['a', 'b'], &['c']), &['a', 'b']);
}

#[test]
fn test_longest_equal_slices_picks_first() {
    assert_eq!(longest(&[1, 2], &[9, 8]), &[1, 2]);
}
