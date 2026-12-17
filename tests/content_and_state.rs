use learn_rust::content::{Content, Difficulty, ProblemKind, ProblemMode};
use learn_rust::state::{Progress, Status};
use std::path::{Path, PathBuf};

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("learn-rust-test-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn discovers_sections_and_problems_in_order() {
    let content = Content::discover(&fixture_root()).unwrap();
    assert_eq!(content.sections.len(), 3);
    let ids: Vec<&str> = content.sections.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["basics", "control", "strings"]);

    // Tracks group the sections; `tracks()` and the field agree.
    assert_eq!(content.tracks().len(), 2);
    assert_eq!(content.tracks.len(), 2);
    let track_ids: Vec<&str> = content.tracks().iter().map(|t| t.id.as_str()).collect();
    assert_eq!(track_ids, ["fundamentals", "text"]);
    assert_eq!(content.tracks()[0].title, "Fundamentals");
    let fund_ids: Vec<&str> = content.tracks()[0]
        .sections
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(fund_ids, ["basics", "control"]);
    let text_ids: Vec<&str> = content.tracks()[1]
        .sections
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(text_ids, ["strings"]);

    // Section guides are read from guide.md; a missing file is empty.
    assert!(content.sections[0].has_guide());
    assert!(content.sections[0].guide.contains("Variables, mutability"));
    assert!(!content.sections[1].has_guide());
    assert!(content.sections[1].guide.is_empty());

    let add = &content.sections[0].problems[0];
    assert_eq!(add.id, "add");
    assert_eq!(add.title, "Add two numbers");
    assert_eq!(add.difficulty, Difficulty::Easy);
    assert_eq!(add.kind, ProblemKind::Implement);
    assert_eq!(add.mode, ProblemMode::Test);
    assert_eq!(add.minutes, Some(5));
    assert_eq!(add.key(), "basics/add");
    assert!(add.statement.contains("Add two numbers"));
    assert_eq!(add.hints.len(), 2);
    assert!(add.hints[0].contains("`+` operator"));

    let need_mut = &content.sections[1].problems[0];
    assert_eq!(need_mut.kind, ProblemKind::Fix);
    assert_eq!(need_mut.kind.to_string(), "fix");
    assert_eq!(need_mut.mode, ProblemMode::Compile);
    assert_eq!(need_mut.key(), "control/need-mut");

    let (_, greet) = content.find("strings/greet").unwrap();
    assert_eq!(greet.kind, ProblemKind::Optimize);
    assert_eq!(greet.kind.to_string(), "optimize");

    assert_eq!(
        add.solution_path(Path::new("/root")),
        Path::new("/root/solutions/basics/add.rs")
    );
    assert!(add.starter_path().ends_with("starter.rs"));
    assert!(add.tests_path().ends_with("tests.rs"));
    assert!(add.reference_path().ends_with("reference.rs"));
}

#[test]
fn find_by_key_and_bare_id() {
    let content = Content::discover(&fixture_root()).unwrap();

    let (_, p) = content.find("basics/add").unwrap();
    assert_eq!(p.id, "add");

    let (section, p) = content.find("greet").unwrap();
    assert_eq!(section.id, "strings");
    assert_eq!(p.id, "greet");

    assert!(content.find("nope").is_none());
    assert!(content.find("basics/nope").is_none());
    assert!(content.find("nope/add").is_none());
}

#[test]
fn progress_round_trip() {
    let root = temp_dir("progress");
    let mut progress = Progress::load(&root).unwrap();
    assert_eq!(progress.version, 1);
    assert_eq!(progress.status("basics/add"), Status::Todo);

    progress.record_run("basics/add", false);
    assert_eq!(progress.status("basics/add"), Status::Attempted);

    progress.record_run("basics/add", true);
    progress.record_run("basics/add", false); // Passed is sticky
    assert_eq!(progress.status("basics/add"), Status::Passed);

    progress.save(&root).unwrap();
    let path = root.join(".learn-rust/progress.json");
    assert!(path.is_file(), "progress file at {}", path.display());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"version\": 1"), "json:\n{text}");

    let loaded = Progress::load(&root).unwrap();
    assert_eq!(loaded.status("basics/add"), Status::Passed);
    let entry = &loaded.problems["basics/add"];
    assert_eq!(entry.attempts, 3);
    assert!(entry.last_run.is_some(), "last_run recorded");

    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn missing_track_toml_is_an_error() {
    let root = temp_dir("missing-track");
    let section = root.join("sections/01-fundamentals/01-basics");
    std::fs::create_dir_all(&section).unwrap();
    std::fs::write(
        section.join("section.toml"),
        "id = \"basics\"\ntitle = \"Basics\"\n",
    )
    .unwrap();
    // No sections/01-fundamentals/track.toml.
    let err = Content::discover(&root).unwrap_err();
    assert!(
        err.to_string().contains("track.toml"),
        "error should name track.toml, got: {err}"
    );
    std::fs::remove_dir_all(&root).ok();
}
