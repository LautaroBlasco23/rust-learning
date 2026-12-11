#[test]
fn test_build_vec() {
    assert_eq!(build_vec(3), vec![1, 2, 3]);
    assert_eq!(build_vec(0), Vec::<i32>::new());
    assert_eq!(build_vec(5), vec![1, 2, 3, 4, 5]);
}
