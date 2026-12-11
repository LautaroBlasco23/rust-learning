#[test]
fn test_boost_both() {
    let mut report = Report {
        math: 80,
        science: 70,
        art: 60,
    };
    boost_both(&mut report);
    assert_eq!(report.math, 90);
    assert_eq!(report.science, 80);
    assert_eq!(report.art, 60);
}
