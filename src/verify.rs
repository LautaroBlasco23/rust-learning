//! Sanity-checking problem content: every shipped problem must be
//! solvable by its reference solution, and its starter must be a
//! genuinely unsolved starting point.
//!
//! Rules per problem:
//!
//! - `reference.rs` must compile and pass every test (for `mode = test`;
//!   for `mode = compile` it must simply compile).
//! - For `mode = test`, `starter.rs` must compile and must *not* pass
//!   every test.
//! - For `mode = compile`, `starter.rs` must fail to compile.

use crate::content::{Content, ProblemMode};
use crate::runner::{self, CompileResult, RunOptions};

/// Outcome of verifying one problem.
#[derive(Debug, Clone)]
pub struct VerifyOutcome {
    /// `"<section-id>/<problem-id>"`.
    pub key: String,
    /// True when every check passed.
    pub ok: bool,
    /// Human-readable reasons when `ok` is false (empty when ok).
    pub messages: Vec<String>,
}

/// Verify every problem in `content`, in presentation order.
pub fn verify_all(content: &Content) -> Vec<VerifyOutcome> {
    content
        .problems()
        .map(|problem| {
            let mut messages = Vec::new();
            let root = &content.root;
            let opts = RunOptions::default();

            // Reference solution: compiles and (in test mode) passes all.
            match runner::run_source(problem, &problem.reference_path(), root, opts.clone()) {
                Ok(report) => match &report.compile {
                    CompileResult::Failed { stderr } => {
                        messages.push(format!(
                            "reference.rs does not compile:\n{}",
                            first_line(stderr)
                        ));
                    }
                    CompileResult::Ok { .. } => {
                        if problem.mode == ProblemMode::Test && !report.all_passed() {
                            let failed: Vec<&str> = report
                                .tests
                                .iter()
                                .filter(|t| !t.passed)
                                .map(|t| t.name.as_str())
                                .collect();
                            if report.tests.is_empty() {
                                messages.push("reference.rs produced no tests".to_string());
                            } else {
                                messages.push(format!(
                                    "reference.rs fails tests: {}",
                                    failed.join(", ")
                                ));
                            }
                        }
                    }
                },
                Err(e) => messages.push(format!("reference.rs run failed: {e}")),
            }

            // Starter code: the unsolved starting point.
            match runner::run_source(problem, &problem.starter_path(), root, opts) {
                Ok(report) => match problem.mode {
                    ProblemMode::Test => match &report.compile {
                        CompileResult::Failed { stderr } => messages.push(format!(
                            "starter.rs does not compile:\n{}",
                            first_line(stderr)
                        )),
                        CompileResult::Ok { .. } => {
                            if report.all_passed() {
                                messages.push("starter.rs already passes every test".to_string());
                            }
                        }
                    },
                    ProblemMode::Compile => match &report.compile {
                        CompileResult::Ok { .. } => messages.push(
                            "starter.rs compiles, but a compile-mode starter must not".to_string(),
                        ),
                        CompileResult::Failed { .. } => {}
                    },
                },
                Err(e) => messages.push(format!("starter.rs run failed: {e}")),
            }

            VerifyOutcome {
                key: problem.key(),
                ok: messages.is_empty(),
                messages,
            }
        })
        .collect()
}

fn first_line(s: &str) -> &str {
    s.lines().next().unwrap_or("").trim()
}
