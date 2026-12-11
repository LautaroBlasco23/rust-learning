#[test]
fn test_indexed_labels() {
    assert_eq!(
        indexed_labels(&[10, 20]),
        vec![String::from("0:10"), String::from("1:20")]
    );
    assert_eq!(indexed_labels(&[]), Vec::<String>::new());
}
