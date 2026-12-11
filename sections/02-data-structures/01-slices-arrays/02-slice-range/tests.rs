#[test]
fn test_middle_slice() {
    let nums = [1, 2, 3, 4, 5];
    assert_eq!(middle_slice(&nums), [2, 3, 4].as_slice());
}

#[test]
fn test_last_two() {
    let nums = [1, 2, 3, 4, 5];
    assert_eq!(last_two(&nums), [4, 5].as_slice());
}
