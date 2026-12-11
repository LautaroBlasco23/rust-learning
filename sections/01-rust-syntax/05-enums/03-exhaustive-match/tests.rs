#[test]
fn test_labels() {
    assert_eq!(label(Status::Pending), "pending");
    assert_eq!(label(Status::Active), "active");
    assert_eq!(label(Status::Done), "done");
}

#[test]
fn test_cancelled_label() {
    assert_eq!(label(Status::Cancelled), "cancelled");
}
