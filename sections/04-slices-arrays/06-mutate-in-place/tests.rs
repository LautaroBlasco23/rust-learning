#[test]
fn test_double_all() {
    let mut nums = vec![1, 2, 3];
    double_all(&mut nums);
    assert_eq!(nums, vec![2, 4, 6]);
}

#[test]
fn test_set_first() {
    let mut nums = [0, 9];
    set_first(&mut nums, 5);
    assert_eq!(nums, [5, 9]);

    let mut empty: [i32; 0] = [];
    set_first(&mut empty, 5);
    assert_eq!(empty.len(), 0);
}
