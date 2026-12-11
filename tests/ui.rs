//! Snapshot-style tests for the TUI using ratatui's `TestBackend`.
//!
//! Each test copies `tests/fixtures` into a fresh temp directory (so
//! opening a problem can create `solutions/` and progress files without
//! touching the fixtures), renders at 120x40, and asserts on the text
//! actually drawn into the buffer.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use learn_rust::content::Content;
use learn_rust::state::Progress;
use learn_rust::ui::App;
use ratatui::backend::TestBackend;
use ratatui::Terminal;
use std::path::{Path, PathBuf};

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let target = dst.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

fn fixture_app(tag: &str) -> (App, PathBuf) {
    let root =
        std::env::temp_dir().join(format!("learn-rust-ui-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    copy_dir(&fixtures, &root);
    let content = Content::discover(&root).expect("fixture content discovers");
    (App::new(content, Progress::default()), root)
}

fn render(app: &mut App) -> String {
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buffer = terminal.backend().buffer().clone();
    let mut out = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            out.push_str(buffer[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn press(app: &mut App, code: KeyCode) {
    app.handle_key(key(code));
}

fn cleanup(root: &Path) {
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn home_screen_shows_header_tree_preview_and_footer() {
    let (mut app, root) = fixture_app("home");
    let screen = render(&mut app);

    // Header
    assert!(screen.contains("learn-rust"), "{screen}");
    assert!(screen.contains("0/3 solved"), "{screen}");

    // Pane titles
    assert!(screen.contains("PROBLEMS"), "{screen}");
    assert!(screen.contains("PREVIEW"), "{screen}");

    // Tree: first section expanded, first problem selected with a todo icon.
    assert!(screen.contains("Basics"), "{screen}");
    assert!(screen.contains("○"), "{screen}");
    assert!(screen.contains("Add two numbers"), "{screen}");
    assert!(screen.contains("0/1"), "{screen}");

    // Preview: title, metadata, statement, solution path, action hints.
    assert!(screen.contains("easy"), "{screen}");
    assert!(screen.contains("status: todo"), "{screen}");
    assert!(screen.contains("0 attempts"), "{screen}");
    assert!(screen.contains("sum of its two arguments"), "{screen}");
    assert!(screen.contains("solutions/basics/add.rs"), "{screen}");
    assert!(screen.contains("open"), "{screen}");

    // Footer keybinding hints.
    assert!(screen.contains("move"), "{screen}");
    assert!(screen.contains("fold"), "{screen}");
    assert!(screen.contains("filter"), "{screen}");
    assert!(screen.contains("help"), "{screen}");
    assert!(screen.contains("quit"), "{screen}");

    cleanup(&root);
}

#[test]
fn problem_screen_shows_statement_code_output_and_footer() {
    let (mut app, root) = fixture_app("problem");
    press(&mut app, KeyCode::Enter);
    let screen = render(&mut app);

    // Breadcrumb + chips
    assert!(
        app.current_problem_key().as_deref() == Some("basics/add"),
        "{screen}"
    );
    assert!(screen.contains("basics"), "{screen}");
    assert!(screen.contains("Add two numbers"), "{screen}");
    assert!(screen.contains("○ todo"), "{screen}");

    // Pane titles; the code title is the exact lowercase relative path.
    assert!(screen.contains("PROBLEM"), "{screen}");
    assert!(screen.contains("OUTPUT"), "{screen}");
    assert!(screen.contains("solutions/basics/add.rs"), "{screen}");
    assert!(screen.contains("read-only"), "{screen}");
    assert!(screen.contains("press e to edit"), "{screen}");

    // Statement + code line numbers.
    assert!(screen.contains("sum of its two"), "{screen}");
    assert!(screen.contains("pub fn add"), "{screen}");

    // Hints line.
    assert!(screen.contains("Hints (2)"), "{screen}");
    assert!(screen.contains("press h to reveal"), "{screen}");

    // Output tabs and footer hints.
    assert!(screen.contains("tests"), "{screen}");
    assert!(screen.contains("compiler"), "{screen}");
    assert!(screen.contains("stdout"), "{screen}");
    assert!(screen.contains("edit"), "{screen}");
    assert!(screen.contains("submit"), "{screen}");
    assert!(screen.contains("hint"), "{screen}");
    assert!(screen.contains("pane"), "{screen}");
    assert!(screen.contains("next"), "{screen}");
    assert!(screen.contains("back"), "{screen}");

    cleanup(&root);
}

#[test]
fn problem_screen_shows_failing_test_output() {
    let (mut app, root) = fixture_app("failing");
    assert!(app.open_problem("basics/add"));
    app.run_blocking(false);
    let screen = render(&mut app);

    // Starter returns 0, so adds_numbers fails with an assertion detail.
    assert!(screen.contains("✗"), "{screen}");
    assert!(screen.contains("adds_numbers"), "{screen}");
    assert!(screen.contains("tests 0/1"), "{screen}");
    assert!(screen.contains("◐ attempted"), "{screen}");

    cleanup(&root);
}

#[test]
fn problem_screen_shows_compile_error_in_compiler_tab() {
    let (mut app, root) = fixture_app("compile-error");
    assert!(app.open_problem("control/need-mut"));
    app.run_blocking(false);
    let screen = render(&mut app);

    // Status chip flips to compile error and the compiler tab is active
    // with rustc's diagnostic verbatim.
    assert!(screen.contains("✗ compile error"), "{screen}");
    assert!(screen.contains("compile error"), "{screen}");
    assert!(screen.contains("error"), "{screen}");
    assert!(screen.contains("cannot assign"), "{screen}");

    cleanup(&root);
}

#[test]
fn help_overlay_shows_keybindings() {
    let (mut app, root) = fixture_app("help");
    press(&mut app, KeyCode::Char('?'));
    let screen = render(&mut app);
    assert!(screen.contains("KEYBINDINGS"), "{screen}");
    assert!(screen.contains("NAVIGATION"), "{screen}");
    assert!(screen.contains("PROBLEM"), "{screen}");
    assert!(screen.contains("open problem"), "{screen}");
    assert!(screen.contains("run visible tests"), "{screen}");
    assert!(screen.contains("output tabs"), "{screen}");
    assert!(screen.contains("1/2/3"), "{screen}");
    assert!(screen.contains("Press"), "{screen}");
    assert!(screen.contains("to close"), "{screen}");

    press(&mut app, KeyCode::Esc);
    let screen = render(&mut app);
    assert!(!screen.contains("KEYBINDINGS"), "{screen}");

    cleanup(&root);
}

#[test]
fn problem_screen_shows_title_once_not_from_statement_h1() {
    let (mut app, root) = fixture_app("title-once");
    // Home preview: tree row + preview heading, but not the statement H1.
    let screen = render(&mut app);
    assert_eq!(screen.matches("Add two numbers").count(), 2, "{screen}");

    // Problem screen: breadcrumb only.
    assert!(app.open_problem("basics/add"));
    let screen = render(&mut app);
    assert_eq!(screen.matches("Add two numbers").count(), 1, "{screen}");

    cleanup(&root);
}

#[test]
fn code_pane_left_right_scrolls_horizontally_and_clamps() {
    let (mut app, root) = fixture_app("hscroll-code-with-a-long-tag-to-make-paths-long");
    let solution = root.join("solutions/basics/add.rs");
    std::fs::create_dir_all(solution.parent().unwrap()).unwrap();
    std::fs::write(
        &solution,
        format!(
            "// {} TAILMARKER\npub fn add(_a: i32, _b: i32) -> i32 {{\n    0\n}}\n",
            "x".repeat(150)
        ),
    )
    .unwrap();
    assert!(app.open_problem("basics/add"));
    // Opening focuses the code pane; render once so viewport widths/maxima
    // are known.
    let screen = render(&mut app);
    assert!(!screen.contains("TAILMARKER"), "{screen}");

    for _ in 0..100 {
        press(&mut app, KeyCode::Right);
    }
    let screen = render(&mut app);
    assert!(screen.contains("TAILMARKER"), "{screen}");
    // Clamped at the longest line: further presses must not scroll past
    // the end into blank space.
    for _ in 0..100 {
        press(&mut app, KeyCode::Right);
    }
    let screen = render(&mut app);
    assert!(screen.contains("TAILMARKER"), "{screen}");

    for _ in 0..100 {
        press(&mut app, KeyCode::Left);
    }
    let screen = render(&mut app);
    assert!(!screen.contains("TAILMARKER"), "{screen}");
    assert!(screen.contains("pub fn add"), "{screen}");

    cleanup(&root);
}

#[test]
fn output_pane_left_right_scrolls_horizontally_and_clamps() {
    let (mut app, root) =
        fixture_app("hscroll-output-clamping-with-a-rather-long-tag-name-here");
    assert!(app.open_problem("control/need-mut"));
    app.run_blocking(false);
    let screen = render(&mut app);
    // Compile failure auto-selects the compiler tab; its diagnostic line
    // carries this temp dir's long absolute path and is clipped.
    assert!(screen.contains("E0384"), "{screen}");
    assert!(!screen.contains(".rs:2:5"), "{screen}");

    press(&mut app, KeyCode::Tab); // code -> output
    for _ in 0..100 {
        press(&mut app, KeyCode::Right);
    }
    let screen = render(&mut app);
    assert!(screen.contains(".rs:2:5"), "{screen}");
    // Clamped: more Right presses keep the line end in view.
    for _ in 0..100 {
        press(&mut app, KeyCode::Right);
    }
    let screen = render(&mut app);
    assert!(screen.contains(".rs:2:5"), "{screen}");

    for _ in 0..100 {
        press(&mut app, KeyCode::Left);
    }
    let screen = render(&mut app);
    assert!(screen.contains("-->"), "{screen}");
    assert!(!screen.contains(".rs:2:5"), "{screen}");

    cleanup(&root);
}

#[test]
fn hint_reveal_and_filter_work() {
    let (mut app, root) = fixture_app("hints-filter");
    assert!(app.open_problem("basics/add"));
    press(&mut app, KeyCode::Char('h'));
    let screen = render(&mut app);
    assert!(screen.contains("Use the"), "{screen}");

    press(&mut app, KeyCode::Esc); // back home
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Char('g'));
    press(&mut app, KeyCode::Char('r'));
    let screen = render(&mut app);
    assert!(screen.contains("/gr"), "{screen}");
    assert!(screen.contains("Greet by name"), "{screen}");
    assert!(!screen.contains("Add two numbers"), "{screen}");

    cleanup(&root);
}
