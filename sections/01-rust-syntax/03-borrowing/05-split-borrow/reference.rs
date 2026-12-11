struct Report {
    math: i32,
    science: i32,
    art: i32,
}

fn boost_both(report: &mut Report) {
    let math = &mut report.math;
    let science = &mut report.science;
    *math += 10;
    *science += 10;
}
