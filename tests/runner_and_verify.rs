use learn_rust::content::{Content, Problem};
use learn_rust::runner::{self, CompileResult, RunOptions};
use learn_rust::verify;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn temp_dir(name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "learn-rust-test-{}-{}-{}",
        std::process::id(),
        name,
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn problem(key: &str) -> (PathBuf, Problem) {
    let root = fixture_root();
    let content = Content::discover(&root).unwrap();
    let (_, p) = content.find(key).unwrap();
    (root, p.clone())
}

/// Write `source` as the solution under a fresh temp root and run it
/// through the public `runner::run` entry point.
fn run_solution(problem_key: &str, source: &str, opts: RunOptions) -> runner::RunReport {
    let (_, problem) = problem(problem_key);
    let root = temp_dir(&format!("run-{}", problem.id));
    let solution = problem.solution_path(&root);
    std::fs::create_dir_all(solution.parent().unwrap()).unwrap();
    std::fs::write(&solution, source).unwrap();
    let report = runner::run(&problem, &root, opts).unwrap();
    std::fs::remove_dir_all(&root).ok();
    report
}

#[test]
fn passing_solution_passes_all_tests() {
    let report = run_solution(
        "basics/add",
        "pub fn add(a: i32, b: i32) -> i32 { a + b }\n",
        RunOptions::default(),
    );
    assert!(
        matches!(report.compile, CompileResult::Ok { .. }),
        "{report:?}"
    );
    assert_eq!(report.tests.len(), 1);
    assert!(report.tests[0].passed);
    assert!(report.all_passed());
    assert!(report.stdout.contains("test result: ok"));
    assert!(!report.timed_out);
}

#[test]
fn failing_solution_reports_failed_test_with_detail() {
    let report = run_solution(
        "basics/add",
        "pub fn add(a: i32, _b: i32) -> i32 { a }\n",
        RunOptions::default(),
    );
    assert!(matches!(report.compile, CompileResult::Ok { .. }));
    assert_eq!(report.tests.len(), 1);
    assert!(!report.tests[0].passed);
    assert!(!report.all_passed());
    let detail = report.tests[0].detail.clone().unwrap_or_default();
    assert!(
        detail.contains("assertion") || detail.contains("left") || detail.contains("panicked"),
        "detail should carry the assertion failure, got:\n{detail}"
    );
}

#[test]
fn non_compiling_solution_captures_rustc_stderr() {
    let report = run_solution(
        "basics/add",
        "pub fn add(a: i32, b: i32) -> i32 { a + + }\n",
        RunOptions::default(),
    );
    match &report.compile {
        CompileResult::Failed { stderr } => {
            assert!(stderr.contains("error"), "stderr:\n{stderr}");
        }
        other => panic!("expected compile failure, got {other:?}"),
    }
    assert!(report.tests.is_empty());
}

#[test]
fn compile_mode_starter_fails_and_reference_compiles() {
    let (root, problem) = problem("control/need-mut");
    let work = temp_dir("compile-mode");

    let starter = runner::run_source(
        &problem,
        &problem.starter_path(),
        &work,
        RunOptions::default(),
    )
    .unwrap();
    match &starter.compile {
        CompileResult::Failed { stderr } => {
            assert!(stderr.contains("error"), "stderr:\n{stderr}");
        }
        other => panic!("starter should not compile, got {other:?}"),
    }

    let reference = runner::run_source(
        &problem,
        &problem.reference_path(),
        &work,
        RunOptions::default(),
    )
    .unwrap();
    assert!(
        matches!(reference.compile, CompileResult::Ok { .. }),
        "{reference:?}"
    );
    let _ = root;
    std::fs::remove_dir_all(&work).ok();
}

/// A solution that only greets "World" correctly: passes the visible
/// test, fails the hidden one.
const PARTIAL_GREET: &str = r#"
pub fn greet(name: &str) -> String {
    if name == "World" {
        "Hello, World!".to_string()
    } else {
        String::new()
    }
}
"#;

#[test]
fn hidden_tests_only_run_on_submit() {
    let visible = run_solution("strings/greet", PARTIAL_GREET, RunOptions::default());
    assert_eq!(visible.tests.len(), 1, "{:?}", visible.tests);
    assert!(visible.all_passed(), "{:?}", visible.tests);

    let submit = run_solution(
        "strings/greet",
        PARTIAL_GREET,
        RunOptions {
            include_hidden: true,
            ..RunOptions::default()
        },
    );
    assert_eq!(submit.tests.len(), 2, "{:?}", submit.tests);
    assert!(!submit.all_passed());
}

#[test]
fn infinite_loop_times_out() {
    let report = run_solution(
        "basics/add",
        "pub fn add(_a: i32, _b: i32) -> i32 { loop {} }\n",
        RunOptions {
            timeout: Duration::from_millis(300),
            ..RunOptions::default()
        },
    );
    assert!(report.timed_out, "{report:?}");
    assert!(!report.all_passed());
    assert!(
        report.duration < Duration::from_secs(10),
        "run should end near the timeout, took {:?}",
        report.duration
    );
}

#[test]
fn verify_all_accepts_fixtures() {
    let root = fixture_root();
    let content = Content::discover(&root).unwrap();
    let outcomes = verify::verify_all(&content);
    assert_eq!(outcomes.len(), 3);
    for outcome in &outcomes {
        assert!(
            outcome.ok,
            "{} failed verification: {:?}",
            outcome.key, outcome.messages
        );
    }
}
