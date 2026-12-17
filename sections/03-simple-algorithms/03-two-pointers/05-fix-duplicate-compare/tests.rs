#[test]
fn returns_unique_prefix_length() {
    let mut nums = vec![1, 1, 2, 2, 3];
    let len = remove_duplicates(&mut nums);
    assert_eq!(len, 3);
    assert_eq!(&nums[..len], &[1, 2, 3]);
}

#[cfg(hidden)]
#[test]
fn handles_empty_and_all_same() {
    let mut empty: Vec<i32> = Vec::new();
    assert_eq!(remove_duplicates(&mut empty), 0);
    let mut same = vec![4, 4, 4];
    let len = remove_duplicates(&mut same);
    assert_eq!(len, 1);
    assert_eq!(&same[..len], &[4]);
}
