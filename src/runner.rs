//! Compiling and running a learner's solution with `rustc` directly.
//!
//! A harness file with two `include!` lines (the solution file and the
//! problem's `tests.rs`, both as absolute paths) is compiled with
//! `rustc --edition 2021 --test --color never` and the resulting test
//! binary is run with `--test-threads=1`. Because both files land in the
//! same module, tests call the solution's items by their plain names.
//! rustc's stderr is captured verbatim: borrow-checker diagnostics are
//! the point of the app, so nothing is reformatted or truncated, and
//! warnings are not suppressed.

use crate::content::Problem;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Options for a single run.
#[derive(Debug, Clone)]
pub struct RunOptions {
    /// Pass `--cfg hidden` so `#[cfg(hidden)]` tests are compiled
    /// (the "submit" run).
    pub include_hidden: bool,
    /// Kill the test binary after this long.
    pub timeout: Duration,
}

impl Default for RunOptions {
    fn default() -> Self {
        RunOptions {
            include_hidden: false,
            timeout: Duration::from_secs(5),
        }
    }
}

/// Outcome of the `rustc` invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileResult {
    /// Compilation succeeded; `warnings` is rustc's stderr (may be empty).
    Ok { warnings: String },
    /// Compilation failed; `stderr` is rustc's stderr, verbatim.
    Failed { stderr: String },
}

/// One test's result, parsed from libtest output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestResult {
    pub name: String,
    pub passed: bool,
    /// Per-test duration when reported by libtest (not reported by the
    /// stable libtest harness, so usually `None`).
    pub duration: Option<Duration>,
    /// Panic/assertion detail from the `---- <name> stdout ----` block.
    pub detail: Option<String>,
}

/// Full report of a run.
#[derive(Debug, Clone)]
pub struct RunReport {
    pub compile: CompileResult,
    /// Parsed per-test results (empty when compilation failed).
    pub tests: Vec<TestResult>,
    /// Raw stdout of the test binary (empty when compilation failed).
    pub stdout: String,
    /// Wall-clock duration of compile + test run.
    pub duration: Duration,
    /// True when the test binary exceeded the timeout and was killed.
    pub timed_out: bool,
}

impl RunReport {
    /// True when compiled and every (non-empty set of) tests passed.
    pub fn all_passed(&self) -> bool {
        matches!(self.compile, CompileResult::Ok { .. })
            && !self.timed_out
            && !self.tests.is_empty()
            && self.tests.iter().all(|t| t.passed)
    }
}

/// Run the learner's solution for `problem`, stored at
/// `problem.solution_path(root)`.
pub fn run(problem: &Problem, root: &Path, opts: RunOptions) -> io::Result<RunReport> {
    let solution = problem.solution_path(root);
    run_source(problem, &solution, root, opts)
}

/// Like [`run`], but compile an arbitrary source file (used by
/// `verify` for `starter.rs` / `reference.rs`).
pub fn run_source(
    problem: &Problem,
    source: &Path,
    root: &Path,
    opts: RunOptions,
) -> io::Result<RunReport> {
    let start = Instant::now();
    let work = recreate_work_dir(root, problem)?;
    let harness = write_harness(&work, problem, source)?;

    let bin = work.join("test-bin");
    let mut cmd = Command::new("rustc");
    cmd.arg("--edition")
        .arg("2021")
        .arg("--test")
        .arg("--color")
        .arg("never");
    if opts.include_hidden {
        cmd.arg("--cfg").arg("hidden");
    }
    cmd.arg("-o").arg(&bin).arg(&harness);
    let output = cmd.output()?;
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

    if !output.status.success() {
        return Ok(RunReport {
            compile: CompileResult::Failed { stderr },
            tests: Vec::new(),
            stdout: String::new(),
            duration: start.elapsed(),
            timed_out: false,
        });
    }

    let (stdout, timed_out) = run_test_binary(&bin, &work, opts.timeout)?;
    let tests = parse_test_output(&stdout);
    Ok(RunReport {
        compile: CompileResult::Ok { warnings: stderr },
        tests,
        stdout,
        duration: start.elapsed(),
        timed_out,
    })
}

/// `<root>/.learn-rust/tmp/<section-id>-<problem-id>/`, recreated empty.
fn recreate_work_dir(root: &Path, problem: &Problem) -> io::Result<PathBuf> {
    let dir_name = format!("{}-{}", problem.section_id, problem.id);
    let dir = root.join(".learn-rust").join("tmp").join(dir_name);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn write_harness(work: &Path, problem: &Problem, source: &Path) -> io::Result<PathBuf> {
    let mut text = format!("include!({});\n", rust_str_literal(&absolute(source)));
    // Compile-mode problems may ship no tests.rs; include it when present.
    if problem.tests_path().exists() {
        text.push_str(&format!(
            "include!({});\n",
            rust_str_literal(&absolute(&problem.tests_path()))
        ));
    }
    let path = work.join("harness.rs");
    fs::write(&path, text)?;
    Ok(path)
}

/// Absolute path for `include!`: canonicalized when the file exists,
/// otherwise made absolute lexically (rustc will report the error).
fn absolute(path: &Path) -> PathBuf {
    if let Ok(p) = fs::canonicalize(path) {
        return p;
    }
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn rust_str_literal(path: &Path) -> String {
    let s = path
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!("\"{s}\"")
}

/// Run the test binary with output redirected to files (so a chatty or
/// looping binary cannot deadlock on a full pipe), enforcing `timeout`.
fn run_test_binary(bin: &Path, work: &Path, timeout: Duration) -> io::Result<(String, bool)> {
    let out_path = work.join("test-stdout.txt");
    let err_path = work.join("test-stderr.txt");
    let stdout_file = fs::File::create(&out_path)?;
    let stderr_file = fs::File::create(&err_path)?;
    let mut child: Child = Command::new(bin)
        .arg("--test-threads=1")
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file))
        .spawn()?;

    let start = Instant::now();
    let timed_out = loop {
        if child.try_wait()?.is_some() {
            break false;
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            break true;
        }
        std::thread::sleep(Duration::from_millis(10));
    };

    let stdout = fs::read_to_string(&out_path).unwrap_or_default();
    let _stderr = fs::read_to_string(&err_path).unwrap_or_default();
    Ok((stdout, timed_out))
}

/// Parse libtest output into per-test results with panic details attached.
fn parse_test_output(stdout: &str) -> Vec<TestResult> {
    let mut tests: Vec<TestResult> = Vec::new();
    let mut lines = stdout.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(rest) = line.strip_prefix("test ") {
            if let Some((name, outcome)) = rest.split_once(" ... ") {
                let outcome = outcome.trim();
                if outcome == "ok" || outcome == "FAILED" {
                    tests.push(TestResult {
                        name: name.trim().to_string(),
                        passed: outcome == "ok",
                        duration: None,
                        detail: None,
                    });
                }
                // `ignored` tests are not reported as results.
                continue;
            }
        }
        if let Some(rest) = line.strip_prefix("---- ") {
            if let Some(name) = rest.strip_suffix(" stdout ----") {
                // libtest emits a blank line after the header, then the
                // panic text, then a blank line before `failures:`.
                let mut detail_lines = Vec::new();
                for l in lines.by_ref() {
                    if l.is_empty() {
                        if detail_lines.is_empty() {
                            continue;
                        }
                        break;
                    }
                    detail_lines.push(l.to_string());
                }
                let detail = detail_lines.join("\n").trim().to_string();
                if let Some(test) = tests.iter_mut().find(|t| t.name == name.trim()) {
                    test.detail = if detail.is_empty() {
                        None
                    } else {
                        Some(detail)
                    };
                }
            }
        }
    }
    tests
}
