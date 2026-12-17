//! `learn-rust` command line interface.
//!
//! Thin wiring over the library: root resolution, subcommands
//! (`list`, `run`, `verify`), progress bookkeeping and exit codes.
//! With no subcommand it launches the terminal UI.

use clap::{Parser, Subcommand};
use learn_rust::content::{Content, ProblemMode};
use learn_rust::runner::{self, CompileResult, RunOptions};
use learn_rust::state::{Progress, Status};
use learn_rust::verify;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "learn-rust",
    version,
    about = "Learn Rust syntax by solving small problems"
)]
struct Cli {
    /// Content root (overrides LEARN_RUST_ROOT and ancestor search).
    #[arg(long, global = true, value_name = "PATH")]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// List tracks, sections and problems with your progress.
    List {
        /// Print machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Run one problem: create its solution file from the starter if
    /// needed, compile and test it, and record the result.
    Run {
        /// Problem key `<section>/<problem>` (or a bare problem id).
        target: String,
        /// Include hidden tests (`#[cfg(hidden)]`).
        #[arg(long)]
        submit: bool,
    },
    /// Check every problem: reference passes, starter is unsolved.
    Verify,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    let root = resolve_root(cli.root)?;
    match cli.command {
        Some(Command::List { json }) => cmd_list(&root, json),
        Some(Command::Run { target, submit }) => cmd_run(&root, &target, submit),
        Some(Command::Verify) => cmd_verify(&root),
        None => cmd_tui(&root),
    }
}

/// Launch the terminal UI (the default with no subcommand).
fn cmd_tui(root: &Path) -> Result<ExitCode, String> {
    let content = Content::discover(root).map_err(|e| e.to_string())?;
    let progress = load_progress(root);
    learn_rust::ui::run(content, progress).map_err(|e| e.to_string())?;
    Ok(ExitCode::SUCCESS)
}

/// `--root`, else `$LEARN_RUST_ROOT`, else the nearest ancestor of the
/// current directory containing a `sections/` directory.
fn resolve_root(flag: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(root) = flag {
        return Ok(root);
    }
    if let Ok(env_root) = std::env::var("LEARN_RUST_ROOT") {
        if !env_root.is_empty() {
            return Ok(PathBuf::from(env_root));
        }
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    for ancestor in cwd.ancestors() {
        if ancestor.join("sections").is_dir() {
            return Ok(ancestor.to_path_buf());
        }
    }
    Err(format!(
        "could not find a learn-rust content root: no ancestor of {} contains a sections/ directory;\n\
         pass --root <path> or set LEARN_RUST_ROOT",
        cwd.display()
    ))
}

fn load_progress(root: &Path) -> Progress {
    match Progress::load(root) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("warning: could not load progress ({e}); starting fresh");
            Progress::default()
        }
    }
}

fn cmd_list(root: &Path, json: bool) -> Result<ExitCode, String> {
    let content = Content::discover(root).map_err(|e| e.to_string())?;
    let progress = load_progress(root);

    let section_json = |s: &learn_rust::content::Section| {
        serde_json::json!({
            "id": s.id,
            "title": s.title,
            "description": s.description,
            "problems": s.problems.iter().map(|p| {
                let entry = progress.problems.get(&p.key());
                serde_json::json!({
                    "id": p.id,
                    "key": p.key(),
                    "title": p.title,
                    "difficulty": p.difficulty.to_string(),
                    "kind": p.kind.to_string(),
                    "mode": p.mode.to_string(),
                    "minutes": p.minutes,
                    "status": progress.status(&p.key()).to_string(),
                    "attempts": entry.map(|e| e.attempts).unwrap_or(0),
                    "last_run": entry.and_then(|e| e.last_run.clone()),
                })
            }).collect::<Vec<_>>(),
        })
    };

    if json {
        let value = serde_json::json!({
            "tracks": content.tracks().iter().map(|t| {
                serde_json::json!({
                    "id": t.id,
                    "title": t.title,
                    "description": t.description,
                    "sections": t.sections.iter().map(section_json).collect::<Vec<_>>(),
                })
            }).collect::<Vec<_>>(),
            "sections": content.sections.iter().map(section_json).collect::<Vec<_>>(),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?
        );
        return Ok(ExitCode::SUCCESS);
    }

    for track in content.tracks() {
        println!("{} — {}", track.title, track.description);
        println!("  ({})", track.id);
        for section in &track.sections {
            println!("  {} — {}", section.title, section.description);
            println!("    ({})", section.id);
            for problem in &section.problems {
                let marker = match progress.status(&problem.key()) {
                    Status::Passed => "[x]",
                    Status::Attempted => "[~]",
                    Status::Todo => "[ ]",
                };
                let minutes = problem
                    .minutes
                    .map(|m| format!(", {m} min"))
                    .unwrap_or_default();
                println!(
                    "    {marker} {}  {}  ({}, {}, {}{})",
                    problem.key(),
                    problem.title,
                    problem.difficulty,
                    problem.kind,
                    problem.mode,
                    minutes
                );
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_run(root: &Path, target: &str, submit: bool) -> Result<ExitCode, String> {
    let content = Content::discover(root).map_err(|e| e.to_string())?;
    let (_, problem) = content
        .find(target)
        .ok_or_else(|| format!("problem not found: {target} (try `learn-rust list`)"))?;
    let problem = problem.clone();

    // Hand the learner the starter code on first run.
    let solution = problem.solution_path(root);
    if !solution.exists() {
        if let Some(dir) = solution.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::copy(problem.starter_path(), &solution).map_err(|e| {
            format!(
                "could not create solution file {} from starter: {e}",
                solution.display()
            )
        })?;
        println!("created {}", solution.display());
    }

    let opts = RunOptions {
        include_hidden: submit,
        ..RunOptions::default()
    };
    let report = runner::run(&problem, root, opts).map_err(|e| e.to_string())?;
    let mut progress = load_progress(root);
    let key = problem.key();

    match &report.compile {
        CompileResult::Failed { stderr } => {
            // Verbatim: these diagnostics are the lesson.
            eprint!("{stderr}");
            if !stderr.ends_with('\n') {
                eprintln!();
            }
            progress.record_run(&key, false);
            let _ = progress.save(root);
            return Ok(ExitCode::from(2));
        }
        CompileResult::Ok { warnings } => {
            if !warnings.is_empty() {
                eprint!("{warnings}");
            }
        }
    }

    if report.timed_out {
        println!(
            "timed out after {}s — the program was killed",
            report_duration_secs(&report)
        );
        print_tests(&report);
        progress.record_run(&key, false);
        let _ = progress.save(root);
        return Ok(ExitCode::FAILURE);
    }

    let passed = if problem.mode == ProblemMode::Compile {
        matches!(report.compile, CompileResult::Ok { .. })
    } else {
        report.all_passed()
    };

    print_tests(&report);
    let passed_count = report.tests.iter().filter(|t| t.passed).count();
    if problem.mode == ProblemMode::Compile {
        println!("compiled successfully");
    } else {
        println!(
            "test result: {} passed; {} failed; {} total",
            passed_count,
            report.tests.len() - passed_count,
            report.tests.len()
        );
    }
    progress.record_run(&key, passed);
    let _ = progress.save(root);

    if passed {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}

fn report_duration_secs(report: &learn_rust::runner::RunReport) -> u64 {
    report.duration.as_secs()
}

fn print_tests(report: &learn_rust::runner::RunReport) {
    for test in &report.tests {
        if test.passed {
            println!("ok      {}", test.name);
        } else {
            println!("FAILED  {}", test.name);
            if let Some(detail) = &test.detail {
                for line in detail.lines() {
                    println!("        {line}");
                }
            }
        }
    }
}

fn cmd_verify(root: &Path) -> Result<ExitCode, String> {
    let content = Content::discover(root).map_err(|e| e.to_string())?;
    let outcomes = verify::verify_all(&content);
    let mut failures = 0;
    for outcome in &outcomes {
        if outcome.ok {
            println!("ok    {}", outcome.key);
        } else {
            failures += 1;
            println!("FAIL  {}: {}", outcome.key, outcome.messages.join("; "));
        }
    }
    println!("{} problems checked, {} failed", outcomes.len(), failures);
    if failures > 0 {
        Ok(ExitCode::FAILURE)
    } else {
        Ok(ExitCode::SUCCESS)
    }
}
