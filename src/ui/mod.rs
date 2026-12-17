//! Terminal UI for `learn-rust`.
//!
//! Two main screens (home problem list and problem workspace) plus a
//! help overlay, matching the approved HTML mockups in `design/`.
//! Runs happen on a worker thread so the UI stays responsive; the
//! editor (`nvim`, falling back to `nano`) is launched by temporarily
//! handing the terminal back.

use crate::content::{Content, Difficulty, Problem, ProblemKind, ProblemMode};
use crate::highlight;
use crate::markdown;
use crate::runner::{self, CompileResult, RunOptions, RunReport};
use crate::state::{Progress, Status};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Gauge, Paragraph, Wrap},
    Frame, Terminal,
};
use std::collections::HashSet;
use std::ffi::OsStr;
use std::io::{self, Stdout};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

// ---------------------------------------------------------------- palette

const BG: Color = Color::Rgb(0x0d, 0x11, 0x17);
const PANE: Color = Color::Rgb(0x11, 0x16, 0x1f);
const PANE_ALT: Color = Color::Rgb(0x16, 0x1c, 0x26);
const BORDER: Color = Color::Rgb(0x2a, 0x34, 0x41);
const FOCUS: Color = Color::Rgb(0xf0, 0x88, 0x3e);
const TEXT: Color = Color::Rgb(0xe6, 0xed, 0xf3);
const MUTED: Color = Color::Rgb(0x8b, 0x94, 0x9e);
const ACCENT: Color = Color::Rgb(0xf0, 0x88, 0x3e);
const GREEN: Color = Color::Rgb(0x3f, 0xb9, 0x50);
const RED: Color = Color::Rgb(0xf8, 0x51, 0x49);
const YELLOW: Color = Color::Rgb(0xd2, 0x99, 0x22);
const BLUE: Color = Color::Rgb(0x58, 0xa6, 0xff);
const MAGENTA: Color = Color::Rgb(0xc6, 0x78, 0xdd);
const CYAN: Color = Color::Rgb(0x39, 0xc5, 0xcf);
const SEL_BG: Color = Color::Rgb(0x1d, 0x26, 0x34);

fn fg(c: Color) -> Style {
    Style::default().fg(c)
}
fn muted() -> Style {
    fg(MUTED)
}
fn difficulty_color(d: Difficulty) -> Color {
    match d {
        Difficulty::Easy => GREEN,
        Difficulty::Medium => YELLOW,
        Difficulty::Hard => RED,
    }
}
fn kind_marker(kind: ProblemKind) -> &'static str {
    match kind {
        ProblemKind::Implement => "(I)",
        ProblemKind::Fix => "(F)",
        ProblemKind::Optimize => "(O)",
    }
}
fn kind_color(kind: ProblemKind) -> Color {
    match kind {
        ProblemKind::Implement => BLUE,
        ProblemKind::Fix => MAGENTA,
        ProblemKind::Optimize => CYAN,
    }
}
fn status_color(s: Status) -> Color {
    match s {
        Status::Passed => GREEN,
        Status::Attempted => YELLOW,
        Status::Todo => MUTED,
    }
}
fn status_icon(s: Status) -> &'static str {
    match s {
        Status::Passed => "✓",
        Status::Attempted => "◐",
        Status::Todo => "○",
    }
}

fn key_chip(key: &str) -> Span<'static> {
    Span::styled(format!(" {key} "), Style::default().fg(BLUE).bg(PANE_ALT))
}

/// A footer-style hint: a key chip followed by its (muted) label.
fn hint_spans(key: &str, label: &str) -> Vec<Span<'static>> {
    vec![key_chip(key), Span::styled(format!(" {label}  "), muted())]
}

fn footer_line(hints: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (k, l) in hints {
        spans.push(key_chip(k));
        spans.push(Span::styled(format!(" {l}  "), muted()));
    }
    Line::from(spans)
}

// ---------------------------------------------------------------- blocks

fn pane_block(title: &str, focused: bool) -> Block<'static> {
    let title_style = if focused { fg(ACCENT) } else { muted() };
    Block::default()
        .borders(Borders::ALL)
        .border_style(fg(if focused { FOCUS } else { BORDER }))
        .style(Style::default().bg(PANE).fg(TEXT))
        .title(Span::styled(format!(" {title} "), title_style))
}

fn bar_block(borders: Borders) -> Block<'static> {
    Block::default()
        .borders(borders)
        .border_style(fg(BORDER))
        .style(Style::default().bg(PANE).fg(TEXT))
}

fn padded(area: Rect) -> Rect {
    if area.width > 12 && area.height > 6 {
        area.inner(Margin {
            horizontal: 1,
            vertical: 1,
        })
    } else {
        area
    }
}

fn relative_path(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.to_string_lossy().replace('\\', "/")
}

// ------------------------------------------------------------------- model

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Problem,
    Guide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HomeFocus {
    Tree,
    Preview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaneFocus {
    Statement,
    Code,
    Output,
}

impl PaneFocus {
    fn cycle(self) -> Self {
        match self {
            PaneFocus::Statement => PaneFocus::Code,
            PaneFocus::Code => PaneFocus::Output,
            PaneFocus::Output => PaneFocus::Statement,
        }
    }
    fn cycle_back(self) -> Self {
        match self {
            PaneFocus::Statement => PaneFocus::Output,
            PaneFocus::Code => PaneFocus::Statement,
            PaneFocus::Output => PaneFocus::Code,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputTab {
    Tests,
    Compiler,
    Stdout,
}

impl OutputTab {
    fn cycle(self) -> Self {
        match self {
            OutputTab::Tests => OutputTab::Compiler,
            OutputTab::Compiler => OutputTab::Stdout,
            OutputTab::Stdout => OutputTab::Tests,
        }
    }
    fn name(self) -> &'static str {
        match self {
            OutputTab::Tests => "tests",
            OutputTab::Compiler => "compiler",
            OutputTab::Stdout => "stdout",
        }
    }
}

/// Columns scrolled per `Left` / `Right` press in the code/output panes.
const H_SCROLL_STEP: u16 = 4;

fn clamp_u16(n: usize) -> u16 {
    n.min(u16::MAX as usize) as u16
}

/// Furthest horizontal offset before a pane's longest line is fully
/// revealed: `longest - viewport`, or `longest` itself when the pane has
/// not been drawn yet (viewport width unknown).
fn horizontal_limit(longest: usize, viewport_width: u16) -> u16 {
    let longest = clamp_u16(longest);
    if viewport_width == 0 {
        longest
    } else {
        longest.saturating_sub(viewport_width)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Track(usize),
    Section(usize, usize),
    Problem(usize, usize, usize),
}

struct RunMessage {
    key: String,
    result: Result<RunReport, String>,
}

struct ProblemView {
    track_idx: usize,
    section_idx: usize,
    problem_idx: usize,
    problem: Problem,
    code: String,
    code_scroll: u16,
    statement_scroll: u16,
    output_scroll: u16,
    code_hscroll: u16,
    output_hscroll: u16,
    code_max: u16,
    statement_max: u16,
    output_max: u16,
    code_hmax: u16,
    output_hmax: u16,
    code_viewport_width: u16,
    output_viewport_width: u16,
    hints_revealed: usize,
    tab: OutputTab,
    report: Option<RunReport>,
    run_error: Option<String>,
    compile_failed: bool,
    focus: PaneFocus,
    confirm_reset: bool,
    message: Option<String>,
}

impl ProblemView {
    fn key(&self) -> String {
        self.problem.key()
    }
}

struct GuideView {
    track_idx: usize,
    section_idx: usize,
    scroll: u16,
    max: u16,
    viewport: u16,
    return_to: Screen,
}

/// The whole TUI state. Pure enough to drive with a `TestBackend`.
pub struct App {
    content: Content,
    progress: Progress,
    screen: Screen,
    expanded_tracks: HashSet<usize>,
    expanded_sections: HashSet<(usize, usize)>,
    selected: usize,
    tree_scroll: usize,
    home_focus: HomeFocus,
    preview_scroll: u16,
    preview_max: u16,
    preview_viewport: u16,
    filter_query: String,
    filter_active: bool,
    show_help: bool,
    show_quit_confirm: bool,
    should_quit: bool,
    pending_edit: bool,
    problem: Option<ProblemView>,
    guide: Option<GuideView>,
    run_rx: Option<Receiver<RunMessage>>,
    running: bool,
    message: Option<String>,
}

impl App {
    pub fn new(content: Content, progress: Progress) -> Self {
        // Default expansion: the first track is expanded and its first
        // section (with problems) is expanded; everything else collapsed.
        let mut expanded_tracks = HashSet::new();
        let mut expanded_sections: HashSet<(usize, usize)> = HashSet::new();
        for (ti, track) in content.tracks.iter().enumerate() {
            if let Some(si) = track.sections.iter().position(|s| !s.problems.is_empty()) {
                expanded_tracks.insert(ti);
                expanded_sections.insert((ti, si));
                break;
            }
        }
        let mut app = App {
            content,
            progress,
            screen: Screen::Home,
            expanded_tracks,
            expanded_sections,
            selected: 0,
            tree_scroll: 0,
            home_focus: HomeFocus::Tree,
            preview_scroll: 0,
            preview_max: 0,
            preview_viewport: 0,
            filter_query: String::new(),
            filter_active: false,
            show_help: false,
            show_quit_confirm: false,
            should_quit: false,
            pending_edit: false,
            problem: None,
            guide: None,
            run_rx: None,
            running: false,
            message: None,
        };
        // Select the first problem row.
        let rows = app.rows();
        if let Some(pos) = rows.iter().position(|r| matches!(r, Row::Problem(_, _, _))) {
            app.selected = pos;
        }
        app
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    /// Whether the quit-confirmation modal is currently open.
    pub fn quit_confirm_open(&self) -> bool {
        self.show_quit_confirm
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn current_problem_key(&self) -> Option<String> {
        self.problem.as_ref().map(|v| v.key())
    }

    // ------------------------------------------------------------ tree rows

    fn problem_matches(&self, track_idx: usize, section_idx: usize, problem: &Problem) -> bool {
        if self.filter_query.is_empty() {
            return true;
        }
        let q = self.filter_query.to_lowercase();
        let track = &self.content.tracks[track_idx];
        let section = &track.sections[section_idx];
        track.title.to_lowercase().contains(&q)
            || track.id.to_lowercase().contains(&q)
            || section.title.to_lowercase().contains(&q)
            || section.id.to_lowercase().contains(&q)
            || problem.title.to_lowercase().contains(&q)
            || problem.id.to_lowercase().contains(&q)
    }

    fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        let filtering = !self.filter_query.is_empty();
        for (ti, track) in self.content.tracks.iter().enumerate() {
            // Matching problem indices per section in this track.
            let mut per_section: Vec<Vec<usize>> = Vec::with_capacity(track.sections.len());
            let mut any_matching = false;
            for (si, section) in track.sections.iter().enumerate() {
                let matching: Vec<usize> = section
                    .problems
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| self.problem_matches(ti, si, p))
                    .map(|(pi, _)| pi)
                    .collect();
                if !matching.is_empty() {
                    any_matching = true;
                }
                per_section.push(matching);
            }
            if filtering && !any_matching {
                continue;
            }
            rows.push(Row::Track(ti));
            if filtering || self.expanded_tracks.contains(&ti) {
                for (si, matching) in per_section.into_iter().enumerate() {
                    if filtering && matching.is_empty() {
                        continue;
                    }
                    rows.push(Row::Section(ti, si));
                    if filtering || self.expanded_sections.contains(&(ti, si)) {
                        for pi in matching {
                            rows.push(Row::Problem(ti, si, pi));
                        }
                    }
                }
            }
        }
        rows
    }

    fn clamp_selected(&mut self) {
        let len = self.rows().len();
        if len == 0 {
            self.selected = 0;
        } else if self.selected >= len {
            self.selected = len - 1;
        }
    }

    fn selected_row(&self) -> Option<Row> {
        let rows = self.rows();
        if rows.is_empty() {
            return None;
        }
        Some(rows[self.selected.min(rows.len() - 1)])
    }

    /// The problem shown in the preview: the selected problem, or the
    /// first (matching) problem of the selected section / track.
    fn preview_problem(&self) -> Option<(usize, usize, usize, &Problem)> {
        match self.selected_row()? {
            Row::Problem(ti, si, pi) => {
                Some((ti, si, pi, &self.content.tracks[ti].sections[si].problems[pi]))
            }
            Row::Section(ti, si) => self.content.tracks[ti].sections[si]
                .problems
                .iter()
                .enumerate()
                .find(|(_, p)| self.problem_matches(ti, si, p))
                .map(|(pi, p)| (ti, si, pi, p)),
            Row::Track(ti) => {
                for (si, section) in self.content.tracks[ti].sections.iter().enumerate() {
                    if let Some((pi, p)) = section
                        .problems
                        .iter()
                        .enumerate()
                        .find(|(_, p)| self.problem_matches(ti, si, p))
                    {
                        return Some((ti, si, pi, p));
                    }
                }
                None
            }
        }
    }

    fn flat_problems(&self) -> Vec<(usize, usize, usize)> {
        let mut out = Vec::new();
        for (ti, t) in self.content.tracks.iter().enumerate() {
            for (si, s) in t.sections.iter().enumerate() {
                for pi in 0..s.problems.len() {
                    out.push((ti, si, pi));
                }
            }
        }
        out
    }

    fn solved_counts(&self) -> (usize, usize) {
        let total = self.content.problems().count();
        let solved = self
            .content
            .problems()
            .filter(|p| self.progress.status(&p.key()) == Status::Passed)
            .count();
        (solved, total)
    }

    fn attempts(&self, key: &str) -> u32 {
        self.progress
            .problems
            .get(key)
            .map(|e| e.attempts)
            .unwrap_or(0)
    }

    // --------------------------------------------------------- problem open

    fn ensure_solution(problem: &Problem, root: &Path) -> Result<PathBuf, String> {
        let solution = problem.solution_path(root);
        if !solution.exists() {
            if let Some(dir) = solution.parent() {
                std::fs::create_dir_all(dir)
                    .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
            }
            std::fs::copy(problem.starter_path(), &solution).map_err(|e| {
                format!(
                    "could not create solution file {} from starter: {e}",
                    solution.display()
                )
            })?;
        }
        Ok(solution)
    }

    fn load_code(problem: &Problem, root: &Path) -> (String, Option<String>) {
        match Self::ensure_solution(problem, root) {
            Ok(path) => match std::fs::read_to_string(&path) {
                Ok(text) => (text, None),
                Err(e) => {
                    let msg = format!("could not read {}: {e}", path.display());
                    match std::fs::read_to_string(problem.starter_path()) {
                        Ok(text) => (text, Some(msg)),
                        Err(_) => (String::new(), Some(msg)),
                    }
                }
            },
            Err(e) => match std::fs::read_to_string(problem.starter_path()) {
                Ok(text) => (text, Some(e)),
                Err(_) => (String::new(), Some(e)),
            },
        }
    }

    /// Open the problem at `(track_idx, section_idx, problem_idx)`,
    /// creating its solution file from the starter when needed.
    pub fn open_problem_at(&mut self, track_idx: usize, section_idx: usize, problem_idx: usize) {
        let Some(problem) = self
            .content
            .tracks
            .get(track_idx)
            .and_then(|t| t.sections.get(section_idx))
            .and_then(|s| s.problems.get(problem_idx))
        else {
            return;
        };
        let problem = problem.clone();
        let (code, load_err) = Self::load_code(&problem, &self.content.root.clone());
        self.expanded_tracks.insert(track_idx);
        self.expanded_sections.insert((track_idx, section_idx));
        self.problem = Some(ProblemView {
            track_idx,
            section_idx,
            problem_idx,
            problem,
            code,
            code_scroll: 0,
            statement_scroll: 0,
            output_scroll: 0,
            code_hscroll: 0,
            output_hscroll: 0,
            code_max: 0,
            statement_max: 0,
            output_max: 0,
            code_hmax: 0,
            output_hmax: 0,
            code_viewport_width: 0,
            output_viewport_width: 0,
            hints_revealed: 0,
            tab: OutputTab::Tests,
            report: None,
            run_error: load_err.clone(),
            compile_failed: false,
            focus: PaneFocus::Code,
            confirm_reset: false,
            message: load_err,
        });
        self.screen = Screen::Problem;
        self.sync_home_selection(track_idx, section_idx, problem_idx);
        self.show_help = false;
    }

    /// Open a problem by key (`"<section>/<problem>"` or bare id).
    pub fn open_problem(&mut self, key: &str) -> bool {
        let flat = self.flat_problems();
        for (ti, si, pi) in flat {
            let problem = &self.content.tracks[ti].sections[si].problems[pi];
            if problem.key() == key || problem.id == key {
                self.open_problem_at(ti, si, pi);
                return true;
            }
        }
        false
    }

    fn sync_home_selection(&mut self, track_idx: usize, section_idx: usize, problem_idx: usize) {
        self.expanded_tracks.insert(track_idx);
        self.expanded_sections.insert((track_idx, section_idx));
        let rows = self.rows();
        if let Some(pos) = rows
            .iter()
            .position(|r| *r == Row::Problem(track_idx, section_idx, problem_idx))
        {
            self.selected = pos;
        }
    }

    fn back_to_home(&mut self) {
        if let Some(view) = &self.problem {
            let (ti, si, pi) = (view.track_idx, view.section_idx, view.problem_idx);
            self.sync_home_selection(ti, si, pi);
        }
        self.screen = Screen::Home;
        self.home_focus = HomeFocus::Tree;
    }

    /// Open the guide of the section at `(track_idx, section_idx)`.
    fn open_guide(&mut self, track_idx: usize, section_idx: usize) {
        if self
            .content
            .tracks
            .get(track_idx)
            .and_then(|t| t.sections.get(section_idx))
            .is_none()
        {
            return;
        }
        let return_to = match self.guide.as_ref() {
            Some(g) if self.screen == Screen::Guide => g.return_to,
            _ => self.screen,
        };
        self.guide = Some(GuideView {
            track_idx,
            section_idx,
            scroll: 0,
            max: 0,
            viewport: 0,
            return_to,
        });
        self.screen = Screen::Guide;
        self.show_help = false;
    }

    /// Close the guide and return to the screen it was opened from.
    fn close_guide(&mut self) {
        let return_to = self
            .guide
            .take()
            .map(|g| g.return_to)
            .unwrap_or(Screen::Home);
        self.screen = match return_to {
            Screen::Guide => Screen::Home,
            Screen::Problem if self.problem.is_none() => Screen::Home,
            other => other,
        };
    }

    fn step_problem(&mut self, delta: i32) {
        let Some(view) = &self.problem else { return };
        let flat = self.flat_problems();
        let cur = flat.iter().position(
            |&(ti, si, pi)| ti == view.track_idx && si == view.section_idx && pi == view.problem_idx,
        );
        let Some(cur) = cur else { return };
        let next = (cur as i32 + delta).clamp(0, flat.len() as i32 - 1);
        if next as usize != cur {
            let (ti, si, pi) = flat[next as usize];
            self.open_problem_at(ti, si, pi);
        }
    }

    // -------------------------------------------------------------- running

    fn reload_code(&mut self) {
        let Some(view) = &self.problem else { return };
        let problem = view.problem.clone();
        let root = self.content.root.clone();
        let (code, err) = match Self::ensure_solution(&problem, &root) {
            Ok(path) => match std::fs::read_to_string(&path) {
                Ok(text) => (text, None),
                Err(e) => (
                    view.code.clone(),
                    Some(format!("could not read {}: {e}", path.display())),
                ),
            },
            Err(e) => (view.code.clone(), Some(e)),
        };
        if let Some(v) = &mut self.problem {
            v.code = code;
            if err.is_some() {
                v.message = err;
            }
        }
    }

    fn start_run(&mut self, include_hidden: bool) {
        if self.running {
            return;
        }
        self.reload_code();
        let Some(view) = &self.problem else { return };
        let problem = view.problem.clone();
        let root = self.content.root.clone();
        let key = problem.key();
        let (tx, rx): (Sender<RunMessage>, Receiver<RunMessage>) = channel();
        let spawned = std::thread::Builder::new()
            .name("learn-rust-runner".to_string())
            .spawn(move || {
                let opts = RunOptions {
                    include_hidden,
                    ..RunOptions::default()
                };
                let result = runner::run(&problem, &root, opts).map_err(|e| e.to_string());
                let _ = tx.send(RunMessage { key, result });
            });
        match spawned {
            Ok(_) => {
                self.run_rx = Some(rx);
                self.running = true;
            }
            Err(e) => {
                self.apply_run_result(
                    view.key(),
                    Err(format!("could not start runner thread: {e}")),
                );
            }
        }
    }

    /// Run synchronously and apply the result. Used by tests; the live
    /// UI goes through [`App::start_run`] + [`App::poll_run`].
    pub fn run_blocking(&mut self, include_hidden: bool) {
        self.reload_code();
        let Some(view) = &self.problem else { return };
        let problem = view.problem.clone();
        let root = self.content.root.clone();
        let opts = RunOptions {
            include_hidden,
            ..RunOptions::default()
        };
        let key = problem.key();
        let result = runner::run(&problem, &root, opts).map_err(|e| e.to_string());
        self.apply_run_result(key, result);
    }

    fn poll_run(&mut self) {
        let Some(rx) = &self.run_rx else { return };
        let mut received = None;
        while let Ok(msg) = rx.try_recv() {
            received = Some(msg);
        }
        if let Some(msg) = received {
            self.apply_run_result(msg.key, msg.result);
        }
    }

    fn apply_run_result(&mut self, key: String, result: Result<RunReport, String>) {
        self.running = false;
        self.run_rx = None;
        let is_current = self
            .problem
            .as_ref()
            .map(|v| v.key() == key)
            .unwrap_or(false);
        if !is_current {
            return;
        }
        match result {
            Err(e) => {
                if let Some(view) = &mut self.problem {
                    view.report = None;
                    view.run_error = Some(e.clone());
                    view.message = Some(e);
                    view.compile_failed = false;
                }
            }
            Ok(report) => {
                let passed = passed_of(&report, self.problem.as_ref().unwrap().problem.mode);
                self.progress.record_run(&key, passed);
                let save_msg = self
                    .progress
                    .save(&self.content.root)
                    .err()
                    .map(|e| format!("could not save progress: {e}"));
                let failed = matches!(report.compile, CompileResult::Failed { .. });
                if let Some(view) = &mut self.problem {
                    view.tab = if failed {
                        OutputTab::Compiler
                    } else {
                        OutputTab::Tests
                    };
                    view.report = Some(report);
                    view.run_error = None;
                    view.compile_failed = failed;
                    view.output_scroll = 0;
                    view.output_hscroll = 0;
                    view.message = save_msg;
                }
            }
        }
    }

    fn reset_solution(&mut self) {
        let Some(view) = &self.problem else { return };
        let problem = view.problem.clone();
        let root = self.content.root.clone();
        let solution = problem.solution_path(&root);
        let result = (|| -> Result<(), String> {
            if let Some(dir) = solution.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            std::fs::copy(problem.starter_path(), &solution)
                .map_err(|e| format!("could not reset {} from starter: {e}", solution.display()))?;
            Ok(())
        })();
        match result {
            Ok(()) => {
                let (code, _) = Self::load_code(&problem, &root);
                if let Some(v) = &mut self.problem {
                    v.code = code;
                    v.code_scroll = 0;
                    v.code_hscroll = 0;
                    v.report = None;
                    v.run_error = None;
                    v.compile_failed = false;
                    v.tab = OutputTab::Tests;
                    v.output_scroll = 0;
                    v.output_hscroll = 0;
                    v.confirm_reset = false;
                    v.message = Some("Solution reset to starter code".to_string());
                }
            }
            Err(e) => {
                if let Some(v) = &mut self.problem {
                    v.confirm_reset = false;
                    v.message = Some(e);
                }
            }
        }
    }

    fn take_pending_edit(&mut self) -> bool {
        let pending = self.pending_edit;
        self.pending_edit = false;
        pending
    }

    /// Path the editor should open, ensuring the solution file exists.
    fn editor_target(&mut self) -> Option<PathBuf> {
        let view = self.problem.as_ref()?;
        let problem = view.problem.clone();
        match Self::ensure_solution(&problem, &self.content.root.clone()) {
            Ok(path) => Some(path),
            Err(e) => {
                if let Some(v) = &mut self.problem {
                    v.message = Some(e);
                }
                None
            }
        }
    }

    fn after_editor(&mut self, spawn_error: Option<String>) {
        self.reload_code();
        if let Some(view) = &mut self.problem {
            view.message = spawn_error;
        }
    }

    // ---------------------------------------------------------------- keys

    fn request_quit(&mut self) {
        self.show_quit_confirm = true;
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        // Quit-confirmation modal captures every key while open.
        if self.show_quit_confirm {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.show_quit_confirm = false;
                    self.should_quit = true;
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.show_quit_confirm = false;
                }
                _ => {}
            }
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.request_quit();
            return;
        }
        if self.show_help {
            match key.code {
                KeyCode::Char('?') | KeyCode::Esc => self.show_help = false,
                KeyCode::Char('q') => self.request_quit(),
                _ => {}
            }
            return;
        }
        if self
            .problem
            .as_ref()
            .map(|v| v.confirm_reset)
            .unwrap_or(false)
            && self.screen == Screen::Problem
        {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => self.reset_solution(),
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    if let Some(v) = &mut self.problem {
                        v.confirm_reset = false;
                    }
                }
                _ => {}
            }
            return;
        }
        if self.filter_active {
            self.handle_filter_key(key);
            return;
        }
        match self.screen {
            Screen::Home => self.handle_home_key(key),
            Screen::Problem => self.handle_problem_key(key),
            Screen::Guide => self.handle_guide_key(key),
        }
    }

    fn handle_guide_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('d') => {
                    self.scroll_guide(true);
                    return;
                }
                KeyCode::Char('u') => {
                    self.scroll_guide(false);
                    return;
                }
                _ => {}
            }
        }
        match key.code {
            KeyCode::Char('q') => self.request_quit(),
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::Esc => self.close_guide(),
            KeyCode::Down | KeyCode::Char('j') => {
                if let Some(g) = &mut self.guide {
                    g.scroll = g.scroll.saturating_add(1);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if let Some(g) = &mut self.guide {
                    g.scroll = g.scroll.saturating_sub(1);
                }
            }
            KeyCode::Char('g') => {
                if let Some(g) = &mut self.guide {
                    g.scroll = 0;
                }
            }
            KeyCode::Char('G') => {
                if let Some(g) = &mut self.guide {
                    g.scroll = g.max;
                }
            }
            _ => {}
        }
    }

    fn handle_filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c) => {
                self.filter_query.push(c);
                self.selected = 0;
                self.tree_scroll = 0;
            }
            KeyCode::Backspace => {
                self.filter_query.pop();
                self.selected = 0;
                self.tree_scroll = 0;
            }
            KeyCode::Enter => {
                self.filter_active = false;
            }
            KeyCode::Esc => {
                self.filter_query.clear();
                self.filter_active = false;
                self.clamp_selected();
            }
            KeyCode::Down => self.move_selection(1),
            KeyCode::Up => self.move_selection(-1),
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: i32) {
        let len = self.rows().len();
        if len == 0 {
            return;
        }
        let next = (self.selected as i32 + delta).clamp(0, len as i32 - 1);
        self.selected = next as usize;
        self.preview_scroll = 0;
    }

    fn fold_selected(&mut self, expand: bool) {
        let Some(row) = self.selected_row() else {
            return;
        };
        match row {
            Row::Track(ti) => {
                if expand {
                    self.expanded_tracks.insert(ti);
                } else {
                    self.expanded_tracks.remove(&ti);
                }
            }
            Row::Section(ti, si) => {
                if expand {
                    self.expanded_sections.insert((ti, si));
                } else {
                    self.expanded_sections.remove(&(ti, si));
                }
            }
            Row::Problem(ti, si, _) => {
                if !expand {
                    self.expanded_sections.remove(&(ti, si));
                    let rows = self.rows();
                    if let Some(pos) = rows.iter().position(|r| *r == Row::Section(ti, si)) {
                        self.selected = pos;
                    }
                } else {
                    self.expanded_sections.insert((ti, si));
                }
            }
        }
    }

    fn open_selected(&mut self) {
        match self.selected_row() {
            Some(Row::Problem(ti, si, pi)) => self.open_problem_at(ti, si, pi),
            Some(Row::Section(ti, si)) => {
                if self.expanded_sections.contains(&(ti, si)) {
                    self.expanded_sections.remove(&(ti, si));
                } else {
                    self.expanded_sections.insert((ti, si));
                }
            }
            Some(Row::Track(ti)) => {
                if self.expanded_tracks.contains(&ti) {
                    self.expanded_tracks.remove(&ti);
                } else {
                    self.expanded_tracks.insert(ti);
                }
            }
            None => {}
        }
    }

    fn handle_home_key(&mut self, key: KeyEvent) {
        // Ctrl-D / Ctrl-U scroll the right preview pane by half a page,
        // even while the tree has focus, so the guide can be read in place.
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('d') => {
                    self.scroll_preview(true);
                    return;
                }
                KeyCode::Char('u') => {
                    self.scroll_preview(false);
                    return;
                }
                _ => {}
            }
        }
        match key.code {
            KeyCode::Char('q') => self.request_quit(),
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::Char('/') => {
                self.filter_active = true;
            }
            KeyCode::Esc => {
                if !self.filter_query.is_empty() {
                    self.filter_query.clear();
                    self.clamp_selected();
                }
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.home_focus = match self.home_focus {
                    HomeFocus::Tree => HomeFocus::Preview,
                    HomeFocus::Preview => HomeFocus::Tree,
                };
            }
            KeyCode::Char('g') => match self.home_focus {
                HomeFocus::Tree => {
                    self.selected = 0;
                    self.tree_scroll = 0;
                    self.preview_scroll = 0;
                }
                HomeFocus::Preview => self.preview_scroll = 0,
            },
            KeyCode::Char('G') => match self.home_focus {
                HomeFocus::Tree => {
                    let len = self.rows().len();
                    if len > 0 {
                        self.selected = len - 1;
                    }
                    self.preview_scroll = 0;
                }
                HomeFocus::Preview => self.preview_scroll = self.preview_max,
            },
            KeyCode::Down => self.home_move(1),
            KeyCode::Up => self.home_move(-1),
            KeyCode::Char('j') => self.home_move(1),
            KeyCode::Char('k') => self.home_move(-1),
            KeyCode::Left | KeyCode::Char('h') => {
                if self.home_focus == HomeFocus::Tree {
                    self.fold_selected(false);
                }
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if self.home_focus == HomeFocus::Tree {
                    self.fold_selected(true);
                }
            }
            KeyCode::Enter => {
                self.open_selected();
            }
            KeyCode::Char('d') => {
                if let Some(Row::Section(ti, si) | Row::Problem(ti, si, _)) =
                    self.selected_row()
                {
                    self.open_guide(ti, si);
                }
            }
            KeyCode::Char('e') => {
                if !matches!(self.selected_row(), Some(Row::Section(_, _))) {
                    if let Some((ti, si, pi, _)) = self.preview_problem() {
                        self.open_problem_at(ti, si, pi);
                        self.pending_edit = true;
                    }
                }
            }
            KeyCode::Char('r') => {
                if !matches!(self.selected_row(), Some(Row::Section(_, _))) {
                    if let Some((ti, si, pi, _)) = self.preview_problem() {
                        self.open_problem_at(ti, si, pi);
                        self.start_run(false);
                    }
                }
            }
            _ => {}
        }
    }

    fn scroll_preview(&mut self, down: bool) {
        let step = (self.preview_viewport / 2).max(1);
        if down {
            self.preview_scroll = self
                .preview_scroll
                .saturating_add(step)
                .min(self.preview_max);
        } else {
            self.preview_scroll = self.preview_scroll.saturating_sub(step);
        }
    }

    fn scroll_guide(&mut self, down: bool) {
        if let Some(g) = &mut self.guide {
            let step = (g.viewport / 2).max(1);
            if down {
                g.scroll = g.scroll.saturating_add(step).min(g.max);
            } else {
                g.scroll = g.scroll.saturating_sub(step);
            }
        }
    }

    fn home_move(&mut self, delta: i32) {
        match self.home_focus {
            HomeFocus::Tree => self.move_selection(delta),
            HomeFocus::Preview => {
                if delta > 0 {
                    self.preview_scroll = (self.preview_scroll + 1)
                        .min(self.preview_max.max(self.preview_scroll + 1));
                } else {
                    self.preview_scroll = self.preview_scroll.saturating_sub(1);
                }
            }
        }
    }

    fn scroll_focused(&mut self, down: bool) {
        let Some(view) = &mut self.problem else {
            return;
        };
        let field = match view.focus {
            PaneFocus::Statement => &mut view.statement_scroll,
            PaneFocus::Code => &mut view.code_scroll,
            PaneFocus::Output => &mut view.output_scroll,
        };
        if down {
            *field = field.saturating_add(1);
        } else {
            *field = field.saturating_sub(1);
        }
    }

    /// Scroll the focused code/output pane horizontally by
    /// [`H_SCROLL_STEP`] columns, clamped so the longest line's end can
    /// just reach the pane edge (never past it). Statement focus ignores
    /// `Left` / `Right`.
    fn hscroll_focused(&mut self, right: bool) {
        let Some(view) = &self.problem else { return };
        let (longest, viewport_width) = match view.focus {
            PaneFocus::Statement => return,
            PaneFocus::Code => {
                let code_lines = highlight::code(&view.code);
                let gutter = format!("{}", code_lines.len()).len();
                // Gutter spans are " " + number padded to `gutter` + "  ".
                let prefix = gutter + 3;
                (
                    code_lines
                        .iter()
                        .map(|l| l.width() + prefix)
                        .max()
                        .unwrap_or(0),
                    view.code_viewport_width,
                )
            }
            PaneFocus::Output => (
                self.output_lines(view)
                    .iter()
                    .map(|l| l.width())
                    .max()
                    .unwrap_or(0),
                view.output_viewport_width,
            ),
        };
        let limit = horizontal_limit(longest, viewport_width);
        if let Some(view) = &mut self.problem {
            let field = match view.focus {
                PaneFocus::Code => {
                    view.code_hmax = limit;
                    &mut view.code_hscroll
                }
                PaneFocus::Output => {
                    view.output_hmax = limit;
                    &mut view.output_hscroll
                }
                PaneFocus::Statement => return,
            };
            *field = if right {
                field.saturating_add(H_SCROLL_STEP).min(limit)
            } else {
                field.saturating_sub(H_SCROLL_STEP)
            };
        }
    }

    fn jump_focused(&mut self, bottom: bool) {
        let Some(view) = &mut self.problem else {
            return;
        };
        let (field, max) = match view.focus {
            PaneFocus::Statement => (&mut view.statement_scroll, view.statement_max),
            PaneFocus::Code => (&mut view.code_scroll, view.code_max),
            PaneFocus::Output => (&mut view.output_scroll, view.output_max),
        };
        *field = if bottom { max } else { 0 };
    }

    fn handle_problem_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.request_quit(),
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::Esc => self.back_to_home(),
            KeyCode::Tab => {
                if let Some(v) = &mut self.problem {
                    v.focus = v.focus.cycle();
                }
            }
            KeyCode::BackTab => {
                if let Some(v) = &mut self.problem {
                    v.focus = v.focus.cycle_back();
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.scroll_focused(true),
            KeyCode::Up | KeyCode::Char('k') => self.scroll_focused(false),
            KeyCode::Char('g') => self.jump_focused(false),
            KeyCode::Char('G') => self.jump_focused(true),
            KeyCode::Char('h') => {
                if let Some(v) = &mut self.problem {
                    if v.hints_revealed < v.problem.hints.len() {
                        v.hints_revealed += 1;
                    }
                }
            }
            KeyCode::Char('e') => {
                if !self.running {
                    self.pending_edit = true;
                }
            }
            KeyCode::Char('r') => self.start_run(false),
            KeyCode::Char('s') => self.start_run(true),
            KeyCode::Char('d') => {
                if let Some((ti, si)) = self.problem.as_ref().map(|v| (v.track_idx, v.section_idx))
                {
                    self.open_guide(ti, si);
                }
            }
            KeyCode::Char('n') => {
                if !self.running {
                    self.step_problem(1);
                }
            }
            KeyCode::Char('N') => {
                if !self.running {
                    self.step_problem(-1);
                }
            }
            KeyCode::Char('R') => {
                if !self.running {
                    if let Some(v) = &mut self.problem {
                        v.confirm_reset = true;
                    }
                }
            }
            KeyCode::Char('1') => {
                if let Some(v) = &mut self.problem {
                    v.tab = OutputTab::Tests;
                    v.output_hscroll = 0;
                }
            }
            KeyCode::Char('2') => {
                if let Some(v) = &mut self.problem {
                    v.tab = OutputTab::Compiler;
                    v.output_hscroll = 0;
                }
            }
            KeyCode::Char('3') => {
                if let Some(v) = &mut self.problem {
                    v.tab = OutputTab::Stdout;
                    v.output_hscroll = 0;
                }
            }
            KeyCode::Char('t') => {
                if let Some(v) = &mut self.problem {
                    v.tab = v.tab.cycle();
                    v.output_hscroll = 0;
                }
            }
            KeyCode::Left => self.hscroll_focused(false),
            KeyCode::Right => self.hscroll_focused(true),
            _ => {}
        }
    }

    // ---------------------------------------------------------------- draw

    pub fn draw(&mut self, frame: &mut Frame) {
        self.poll_run();
        let area = frame.area();
        frame.render_widget(Block::default().style(Style::default().bg(BG)), area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Min(0),
                Constraint::Length(2),
            ])
            .split(area);
        match self.screen {
            Screen::Home => {
                self.draw_home_top(frame, chunks[0]);
                self.draw_home(frame, chunks[1]);
                self.draw_home_footer(frame, chunks[2]);
            }
            Screen::Problem => {
                self.draw_problem_top(frame, chunks[0]);
                self.draw_problem(frame, chunks[1]);
                self.draw_problem_footer(frame, chunks[2]);
            }
            Screen::Guide => {
                self.draw_guide_top(frame, chunks[0]);
                self.draw_guide(frame, chunks[1]);
                self.draw_guide_footer(frame, chunks[2]);
            }
        }
        if self.show_help {
            self.draw_help(frame, area);
        }
        if self.show_quit_confirm {
            self.draw_quit_confirm(frame, area);
        }
    }

    fn draw_home_top(&self, frame: &mut Frame, area: Rect) {
        let (solved, total) = self.solved_counts();
        let solved_text = format!("{solved}/{total} solved");
        let bar_width: u16 = if area.width >= 70 {
            15
        } else if area.width >= 45 {
            10
        } else {
            0
        };
        let right_width =
            (solved_text.chars().count() as u16) + bar_width + if bar_width > 0 { 2 } else { 0 };
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(right_width)])
            .split(area);
        let brand = Line::from(vec![
            Span::styled(
                "learn-rust",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" v{}", env!("CARGO_PKG_VERSION")), muted()),
        ]);
        frame.render_widget(
            Paragraph::new(brand).block(bar_block(Borders::BOTTOM)),
            chunks[0],
        );
        if bar_width > 0 {
            let sub = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Min(0), Constraint::Length(bar_width)])
                .spacing(2)
                .split(chunks[1]);
            let mut spans = Vec::new();
            if let Some((a, b)) = solved_text.split_once(' ') {
                spans.push(Span::styled(
                    a.to_string(),
                    Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::styled(format!(" {b}"), muted()));
            } else {
                spans.push(Span::styled(solved_text.clone(), muted()));
            }
            frame.render_widget(
                Paragraph::new(Line::from(spans))
                    .block(bar_block(Borders::BOTTOM))
                    .alignment(Alignment::Right),
                sub[0],
            );
            let ratio = if total == 0 {
                0.0
            } else {
                solved as f64 / total as f64
            };
            frame.render_widget(
                Gauge::default()
                    .gauge_style(Style::default().fg(ACCENT).bg(PANE_ALT))
                    .ratio(ratio)
                    .label("")
                    .block(bar_block(Borders::BOTTOM)),
                sub[1],
            );
        } else {
            frame.render_widget(
                Paragraph::new(Span::styled(solved_text, muted()))
                    .block(bar_block(Borders::BOTTOM))
                    .alignment(Alignment::Right),
                chunks[1],
            );
        }
    }

    fn draw_home_footer(&self, frame: &mut Frame, area: Rect) {
        let (solved, total) = self.solved_counts();
        let right = Line::from(Span::styled(format!("{solved}/{total} solved"), muted()));
        let left: Line = if self.filter_active {
            let mut spans = vec![Span::styled(
                format!("/{} ", self.filter_query),
                Style::default().fg(BLUE).bg(PANE_ALT),
            )];
            spans.extend(hint_spans("Enter", "confirm"));
            spans.extend(hint_spans("Esc", "cancel"));
            Line::from(spans)
        } else if !self.filter_query.is_empty() {
            let mut spans = vec![Span::styled(
                format!("/{}  ", self.filter_query),
                Style::default().fg(BLUE).bg(PANE_ALT),
            )];
            spans.extend(hint_spans("Esc", "clear"));
            spans.extend(hint_spans("?", "help"));
            Line::from(spans)
        } else if let Some(msg) = &self.message {
            Line::from(Span::styled(msg.clone(), fg(YELLOW)))
        } else {
            footer_line(&[
                ("j/k", "move"),
                ("h/l", "fold"),
                ("Enter", "open"),
                ("d", "guide"),
                ("Ctrl+D", "scroll"),
                ("/", "filter"),
                ("?", "help"),
                ("q", "quit"),
            ])
        };
        draw_footer(frame, area, left, right);
    }

    fn draw_home(&mut self, frame: &mut Frame, area: Rect) {
        let area = padded(area);
        let chunks = if area.width >= 70 {
            Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
                .spacing(1)
                .split(area)
        } else {
            Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
                .spacing(1)
                .split(area)
        };
        self.draw_tree(frame, chunks[0]);
        self.draw_preview(frame, chunks[1]);
    }

    fn draw_tree(&mut self, frame: &mut Frame, area: Rect) {
        let focused = self.home_focus == HomeFocus::Tree;
        let block = pane_block("PROBLEMS", focused);
        let inner = block.inner(area);
        let rows = self.rows();
        self.clamp_selected();
        let height = inner.height as usize;
        if height > 0 && !rows.is_empty() {
            if self.selected < self.tree_scroll {
                self.tree_scroll = self.selected;
            } else if self.selected >= self.tree_scroll + height {
                self.tree_scroll = self.selected + 1 - height;
            }
            let max_scroll = rows.len().saturating_sub(height);
            if self.tree_scroll > max_scroll {
                self.tree_scroll = max_scroll;
            }
        }
        let width = inner.width as usize;
        let mut lines: Vec<Line<'static>> = Vec::new();
        if rows.is_empty() {
            lines.push(Line::from(Span::styled("  no matching problems", muted())));
        }
        for (idx, row) in rows.iter().enumerate().skip(self.tree_scroll) {
            if lines.len() >= height && height > 0 {
                break;
            }
            let selected = idx == self.selected;
            lines.push(self.tree_row_line(*row, selected, width));
        }
        frame.render_widget(
            Paragraph::new(lines)
                .block(block)
                .style(Style::default().bg(PANE)),
            area,
        );
    }

    fn tree_row_line(&self, row: Row, selected: bool, width: usize) -> Line<'static> {
        let bg = if selected { SEL_BG } else { PANE };
        let bar_style = Style::default().bg(bg);
        let mut spans: Vec<Span<'static>> = vec![if selected {
            Span::styled("▌▌", Style::default().fg(ACCENT).bg(bg))
        } else {
            Span::styled("  ", bar_style)
        }];
        // Append `title` plus a right-aligned `done/total` counter.
        let push_counter_row = |spans: &mut Vec<Span<'static>>,
                                    title: String,
                                    counter: String,
                                    title_style: Style| {
            spans.push(Span::styled(title, title_style));
            let used: usize = spans.iter().map(|s| s.width()).sum();
            let counter_width = counter.chars().count();
            let pad = width.saturating_sub(used + counter_width).max(1);
            spans.push(Span::styled(" ".repeat(pad), Style::default().bg(bg)));
            spans.push(Span::styled(counter, Style::default().fg(MUTED).bg(bg)));
        };
        let filtering = !self.filter_query.is_empty();
        match row {
            Row::Track(ti) => {
                let track = &self.content.tracks[ti];
                let expanded = self.expanded_tracks.contains(&ti)
                    || (filtering
                        && track.sections.iter().enumerate().any(|(si, s)| {
                            s.problems.iter().any(|p| self.problem_matches(ti, si, p))
                        }));
                let (done, total) = track
                    .sections
                    .iter()
                    .flat_map(|s| s.problems.iter())
                    .fold((0usize, 0usize), |(d, t), p| {
                        (
                            d + usize::from(self.progress.status(&p.key()) == Status::Passed),
                            t + 1,
                        )
                    });
                spans.push(Span::styled(
                    if expanded { "▾ " } else { "▸ " },
                    Style::default().fg(MUTED).bg(bg),
                ));
                let title_style = Style::default()
                    .fg(TEXT)
                    .bg(bg)
                    .add_modifier(Modifier::BOLD);
                push_counter_row(
                    &mut spans,
                    track.title.clone(),
                    format!("{done}/{total}"),
                    title_style,
                );
            }
            Row::Section(ti, si) => {
                let section = &self.content.tracks[ti].sections[si];
                let expanded = self.expanded_sections.contains(&(ti, si))
                    || (filtering
                        && section
                            .problems
                            .iter()
                            .any(|p| self.problem_matches(ti, si, p)));
                let done = section
                    .problems
                    .iter()
                    .filter(|p| self.progress.status(&p.key()) == Status::Passed)
                    .count();
                let counter = format!("{done}/{}", section.problems.len());
                spans.push(Span::styled("  ", bar_style));
                spans.push(Span::styled(
                    if expanded { "▾ " } else { "▸ " },
                    Style::default().fg(MUTED).bg(bg),
                ));
                let title_style = Style::default().fg(TEXT).bg(bg);
                let title_style = if selected {
                    title_style.add_modifier(Modifier::BOLD)
                } else {
                    title_style
                };
                push_counter_row(&mut spans, section.title.clone(), counter, title_style);
            }
            Row::Problem(ti, si, pi) => {
                let problem = &self.content.tracks[ti].sections[si].problems[pi];
                let status = self.progress.status(&problem.key());
                spans.push(Span::styled("    ", bar_style));
                spans.push(Span::styled(
                    status_icon(status),
                    Style::default().fg(status_color(status)).bg(bg),
                ));
                spans.push(Span::styled(" ", bar_style));
                spans.push(Span::styled(
                    kind_marker(problem.kind),
                    Style::default().fg(kind_color(problem.kind)).bg(bg),
                ));
                spans.push(Span::styled(" ", bar_style));
                let title_style = Style::default().fg(TEXT).bg(bg);
                let title_style = if selected {
                    title_style.add_modifier(Modifier::BOLD)
                } else {
                    title_style
                };
                spans.push(Span::styled(problem.title.clone(), title_style));
                let used: usize = spans.iter().map(|s| s.width()).sum();
                if width > used {
                    spans.push(Span::styled(" ".repeat(width - used), bar_style));
                }
            }
        }
        Line::from(spans)
    }

    fn draw_preview(&mut self, frame: &mut Frame, area: Rect) {
        let focused = self.home_focus == HomeFocus::Preview;
        let block = pane_block("PREVIEW", focused);
        let inner = block.inner(area);
        let mut lines: Vec<Line<'static>> = Vec::new();
        match self.selected_row() {
            Some(Row::Section(ti, si)) => {
                let section = self.content.tracks[ti].sections[si].clone();
                lines.push(Line::from(vec![
                    Span::styled(
                        section.title.clone(),
                        Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("  "),
                    Span::styled(
                        " GUIDE ",
                        Style::default().fg(ACCENT).bg(PANE_ALT),
                    ),
                ]));
                if !section.description.is_empty() {
                    lines.push(Line::from(Span::styled(section.description.clone(), muted())));
                }
                lines.push(Line::from(""));
                if section.has_guide() {
                    lines.extend(
                        markdown::render_problem_statement(&section.guide, &section.title).lines,
                    );
                } else {
                    lines.push(Line::from(Span::styled(
                        "No guide yet for this section.",
                        muted(),
                    )));
                }
                lines.push(Line::from(""));
                let mut actions: Vec<Span<'static>> = Vec::new();
                actions.extend(hint_spans("d", "open guide"));
                lines.push(Line::from(actions));
            }
            _ => match self.preview_problem() {
                Some((ti, si, _pi, problem)) => {
                    let section = self.content.tracks[ti].sections[si].clone();
                    let problem = problem.clone();
                    let status = self.progress.status(&problem.key());
                    let attempts = self.attempts(&problem.key());
                    lines.push(Line::from(vec![
                        Span::styled(
                            problem.title.clone(),
                            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
                        ),
                        Span::raw("  "),
                        Span::styled(
                            format!(" {} ", problem.kind),
                            Style::default()
                                .fg(kind_color(problem.kind))
                                .bg(PANE_ALT),
                        ),
                        Span::raw(" "),
                        Span::styled(
                            format!(" {} ", problem.difficulty),
                            Style::default()
                                .fg(difficulty_color(problem.difficulty))
                                .bg(PANE_ALT),
                        ),
                    ]));
                    let mut meta_parts: Vec<String> = vec![section.id.clone()];
                    meta_parts.push(format!("kind: {}", problem.kind));
                    if let Some(m) = problem.minutes {
                        meta_parts.push(format!("{m} min"));
                    }
                    meta_parts.push(format!("status: {status}"));
                    meta_parts.push(format!("{attempts} attempts"));
                    lines.push(Line::from(Span::styled(meta_parts.join(" · "), muted())));
                    lines.push(Line::from(""));
                    lines.extend(
                        markdown::render_problem_statement(&problem.statement, &problem.title)
                            .lines,
                    );
                    lines.push(Line::from(""));
                    let rel = relative_path(
                        &self.content.root,
                        &problem.solution_path(&self.content.root),
                    );
                    lines.push(Line::from(vec![
                        Span::styled("Your solution: ", muted()),
                        Span::styled(rel, fg(BLUE)),
                    ]));
                    lines.push(Line::from(""));
                    let mut actions: Vec<Span<'static>> = Vec::new();
                    actions.extend(hint_spans("Enter", "open"));
                    actions.extend(hint_spans("e", "edit"));
                    // last hint has no trailing label padding requirement; keep consistent
                    actions.extend(hint_spans("r", "run"));
                    lines.push(Line::from(actions));
                }
                None => {
                    lines.push(Line::from(Span::styled("No problems found.", muted())));
                }
            },
        }
        let total = wrapped_line_count(&lines, inner.width.max(1));
        let text = Text::from(lines);
        let para = Paragraph::new(text)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((self.preview_scroll, 0));
        self.preview_viewport = inner.height;
        self.preview_max = total
            .saturating_sub(inner.height as usize)
            .min(u16::MAX as usize) as u16;
        if self.preview_scroll > self.preview_max {
            self.preview_scroll = self.preview_max;
        }
        let para = para.scroll((self.preview_scroll, 0));
        frame.render_widget(para, area);
    }

    // ----------------------------------------------------------- guide draw

    fn draw_guide_top(&self, frame: &mut Frame, area: Rect) {
        let Some(g) = &self.guide else {
            frame.render_widget(Paragraph::new("").block(bar_block(Borders::BOTTOM)), area);
            return;
        };
        let section = &self.content.tracks[g.track_idx].sections[g.section_idx];
        let crumbs = Line::from(vec![
            Span::styled(section.id.clone(), muted()),
            Span::styled(" > ", fg(ACCENT)),
            Span::styled(
                "guide",
                Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(crumbs).block(bar_block(Borders::BOTTOM)),
            area,
        );
    }

    fn draw_guide(&mut self, frame: &mut Frame, area: Rect) {
        let Some(g) = &self.guide else {
            frame.render_widget(pane_block("GUIDE", true), area);
            return;
        };
        let section = self.content.tracks[g.track_idx].sections[g.section_idx].clone();
        let block = pane_block("GUIDE", true);
        let inner = block.inner(area);
        let mut lines: Vec<Line<'static>> = Vec::new();
        lines.push(Line::from(Span::styled(
            section.title.clone(),
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        )));
        if !section.description.is_empty() {
            lines.push(Line::from(Span::styled(section.description.clone(), muted())));
        }
        lines.push(Line::from(""));
        if section.has_guide() {
            lines.extend(
                markdown::render_problem_statement(&section.guide, &section.title).lines,
            );
        } else {
            lines.push(Line::from(Span::styled(
                "No guide yet for this section.",
                muted(),
            )));
        }
        let total = wrapped_line_count(&lines, inner.width.max(1));
        let max = total
            .saturating_sub(inner.height as usize)
            .min(u16::MAX as usize) as u16;
        let scroll = if let Some(g) = &mut self.guide {
            g.viewport = inner.height;
            g.max = max;
            if g.scroll > g.max {
                g.scroll = g.max;
            }
            g.scroll
        } else {
            0
        };
        let para = Paragraph::new(Text::from(lines))
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0));
        frame.render_widget(para, area);
    }

    fn draw_guide_footer(&self, frame: &mut Frame, area: Rect) {
        let left = footer_line(&[
            ("j/k", "scroll"),
            ("Ctrl+D", "half page"),
            ("g/G", "top/bottom"),
            ("Esc", "back"),
            ("?", "help"),
            ("q", "quit"),
        ]);
        draw_footer(frame, area, left, Line::from(""));
    }

    // --------------------------------------------------------- problem draw

    fn problem_status_chip(&self, view: &ProblemView) -> (String, Color) {
        if view.compile_failed {
            return ("✗ compile error".to_string(), RED);
        }
        let status = self.progress.status(&view.key());
        let text = match status {
            Status::Passed => "✓ passed",
            Status::Attempted => "◐ attempted",
            Status::Todo => "○ todo",
        };
        (text.to_string(), status_color(status))
    }

    fn draw_problem_top(&self, frame: &mut Frame, area: Rect) {
        let Some(view) = &self.problem else {
            frame.render_widget(Paragraph::new("").block(bar_block(Borders::BOTTOM)), area);
            return;
        };
        let (status_text, status_color) = self.problem_status_chip(view);
        let kind_text = format!(" {} ", view.problem.kind);
        let diff_text = format!(" {} ", view.problem.difficulty);
        let status_chip = format!(" {status_text} ");
        let running_text = if self.running {
            " running… ".to_string()
        } else {
            String::new()
        };
        let right_width = (kind_text.chars().count()
            + diff_text.chars().count()
            + status_chip.chars().count()
            + running_text.chars().count()
            + 3) as u16;
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(right_width)])
            .split(area);
        let crumbs = Line::from(vec![
            Span::styled(view.problem.section_id.clone(), muted()),
            Span::styled(" > ", fg(ACCENT)),
            Span::styled(
                view.problem.title.clone(),
                Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(crumbs).block(bar_block(Borders::BOTTOM)),
            chunks[0],
        );
        let mut spans = vec![
            Span::styled(
                kind_text,
                Style::default()
                    .fg(kind_color(view.problem.kind))
                    .bg(PANE_ALT),
            ),
            Span::raw(" "),
            Span::styled(
                diff_text,
                Style::default()
                    .fg(difficulty_color(view.problem.difficulty))
                    .bg(PANE_ALT),
            ),
            Span::raw(" "),
            Span::styled(status_chip, Style::default().fg(status_color).bg(PANE_ALT)),
        ];
        if !running_text.is_empty() {
            spans.push(Span::raw(" "));
            spans.push(Span::styled(running_text, fg(ACCENT)));
        }
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .block(bar_block(Borders::BOTTOM))
                .alignment(Alignment::Right),
            chunks[1],
        );
    }

    fn draw_problem_footer(&self, frame: &mut Frame, area: Rect) {
        let Some(view) = &self.problem else {
            draw_footer(frame, area, Line::from(""), Line::from(""));
            return;
        };
        let left: Line = if view.confirm_reset {
            Line::from(vec![
                Span::styled(
                    "Reset solution to starter? ",
                    Style::default().fg(RED).add_modifier(Modifier::BOLD),
                ),
                key_chip("y"),
                Span::styled(" confirm  ", muted()),
                key_chip("n"),
                Span::styled(" / ", muted()),
                key_chip("Esc"),
                Span::styled(" cancel", muted()),
            ])
        } else if self.running {
            let mut spans = footer_line(&[
                ("e", "edit"),
                ("r", "run"),
                ("s", "submit"),
                ("h", "hint"),
                ("d", "guide"),
                ("Tab", "pane"),
                ("n", "next"),
                ("Esc", "back"),
            ])
            .spans;
            spans.push(Span::styled("running…", fg(ACCENT)));
            Line::from(spans)
        } else if let Some(msg) = &view.message {
            Line::from(vec![Span::styled(msg.clone(), fg(YELLOW)), Span::raw("  ")])
        } else {
            footer_line(&[
                ("e", "edit"),
                ("r", "run"),
                ("s", "submit"),
                ("h", "hint"),
                ("d", "guide"),
                ("Tab", "pane"),
                ("n", "next"),
                ("Esc", "back"),
            ])
        };
        let right_spans: Vec<Span<'static>> = if self.running {
            vec![Span::styled("running…", fg(ACCENT))]
        } else if view.compile_failed {
            vec![Span::styled("compile error", fg(RED))]
        } else if let Some(report) = &view.report {
            match &report.compile {
                CompileResult::Failed { .. } => vec![Span::styled("compile error", fg(RED))],
                CompileResult::Ok { .. } => {
                    if report.tests.is_empty() {
                        vec![Span::styled("compiled", fg(GREEN))]
                    } else {
                        let passed = report.tests.iter().filter(|t| t.passed).count();
                        let ok = report.all_passed();
                        vec![Span::styled(
                            format!("tests {}/{}", passed, report.tests.len()),
                            fg(if ok { GREEN } else { YELLOW }),
                        )]
                    }
                }
            }
        } else if let Some(msg) = &view.message {
            let _ = msg;
            vec![Span::styled("", muted())]
        } else {
            vec![Span::styled("", muted())]
        };
        draw_footer(frame, area, left, Line::from(right_spans));
    }

    fn draw_problem(&mut self, frame: &mut Frame, area: Rect) {
        let area = padded(area);
        let (left_area, right_area) = if area.width >= 70 {
            let c = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
                .spacing(1)
                .split(area);
            (c[0], c[1])
        } else {
            let c = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
                .spacing(1)
                .split(area);
            (c[0], c[1])
        };
        self.draw_statement(frame, left_area);
        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(46), Constraint::Percentage(54)])
            .spacing(1)
            .split(right_area);
        self.draw_code(frame, right[0]);
        self.draw_output(frame, right[1]);
    }

    fn draw_statement(&mut self, frame: &mut Frame, area: Rect) {
        let focused = self
            .problem
            .as_ref()
            .map(|v| v.focus == PaneFocus::Statement)
            .unwrap_or(false);
        let block = pane_block("PROBLEM", focused);
        let inner = block.inner(area);
        let Some(view) = &self.problem else { return };
        let mut lines: Vec<Line<'static>> = markdown::render_problem_statement(
            &view.problem.statement,
            &view.problem.title,
        )
        .lines;
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("Hints ({}) — press h to reveal", view.problem.hints.len()),
            muted(),
        )));
        for hint in view.problem.hints.iter().take(view.hints_revealed) {
            lines.push(Line::from(""));
            lines.extend(markdown::render(hint).lines);
        }
        let total = wrapped_line_count(&lines, inner.width.max(1));
        let paragraph = Paragraph::new(Text::from(lines))
            .block(block)
            .wrap(Wrap { trim: false });
        let max_scroll = total
            .saturating_sub(inner.height as usize)
            .min(u16::MAX as usize) as u16;
        let view = self.problem.as_mut().unwrap();
        view.statement_max = max_scroll;
        if view.statement_scroll > max_scroll {
            view.statement_scroll = max_scroll;
        }
        let paragraph = paragraph.scroll((view.statement_scroll, 0));
        frame.render_widget(paragraph, area);
    }

    fn draw_code(&mut self, frame: &mut Frame, area: Rect) {
        let Some(view) = &self.problem else { return };
        let focused = view.focus == PaneFocus::Code;
        let rel = relative_path(
            &self.content.root,
            &view.problem.solution_path(&self.content.root),
        );
        // Title: "<path> ... read-only · press e to edit" on the top border.
        let right_label = "read-only · press e to edit";
        let left_title = format!(" {rel} ");
        let right_title = format!("{right_label} ");
        let border_width = area.width.saturating_sub(2) as usize;
        let used = left_title.chars().count() + right_title.chars().count();
        let title_style = if focused { fg(ACCENT) } else { muted() };
        let title: Line<'static> = if border_width >= used {
            Line::from(vec![
                Span::styled(left_title, title_style),
                Span::styled(" ".repeat(border_width - used), Style::default().bg(PANE)),
                Span::styled(right_title, muted()),
            ])
        } else {
            Line::from(Span::styled(left_title, title_style))
        };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(fg(if focused { FOCUS } else { BORDER }))
            .style(Style::default().bg(PANE).fg(TEXT))
            .title(title);
        let inner = block.inner(area);

        let mut code_lines = highlight::code(&view.code);
        if view.code.ends_with('\n') {
            if let Some(last) = code_lines.last() {
                if last.width() == 0 {
                    code_lines.pop();
                }
            }
        }
        if code_lines.is_empty() {
            code_lines.push(Line::from(Span::styled("(empty file)", muted())));
        }
        let gutter = format!("{}", code_lines.len()).len();
        let mut lines: Vec<Line<'static>> = Vec::with_capacity(code_lines.len());
        for (i, line) in code_lines.iter().enumerate() {
            let mut spans = vec![Span::styled(format!(" {:>gutter$}  ", i + 1), muted())];
            spans.extend(line.spans.iter().cloned());
            lines.push(Line::from(spans));
        }
        let total = lines.len();
        let max_scroll = total
            .saturating_sub(inner.height as usize)
            .min(u16::MAX as usize) as u16;
        let longest = lines.iter().map(|l| l.width()).max().unwrap_or(0);
        let hmax = horizontal_limit(longest, inner.width);
        let fallback_scroll = view.code_scroll.min(max_scroll);
        let (code_scroll, code_hscroll) = if let Some(v) = &mut self.problem {
            v.code_max = max_scroll;
            v.code_hmax = hmax;
            v.code_viewport_width = inner.width;
            if v.code_scroll > max_scroll {
                v.code_scroll = max_scroll;
            }
            if v.code_hscroll > hmax {
                v.code_hscroll = hmax;
            }
            (v.code_scroll, v.code_hscroll)
        } else {
            (fallback_scroll, 0)
        };
        let paragraph = Paragraph::new(Text::from(lines))
            .block(block)
            .scroll((code_scroll, code_hscroll));
        frame.render_widget(paragraph, area);
    }

    fn run_summary(&self, view: &ProblemView) -> String {
        if self.running {
            return "running…".to_string();
        }
        match &view.report {
            None => {
                if let Some(err) = &view.run_error {
                    let _ = err;
                    "run failed".to_string()
                } else {
                    "no runs yet".to_string()
                }
            }
            Some(report) => {
                let secs = report.duration.as_secs_f64();
                match &report.compile {
                    CompileResult::Failed { .. } => format!("compile error · {secs:.2}s"),
                    CompileResult::Ok { .. } => {
                        if report.tests.is_empty() {
                            format!("compiled · {secs:.2}s")
                        } else {
                            let passed = report.tests.iter().filter(|t| t.passed).count();
                            let mut s =
                                format!("tests {}/{} · {secs:.2}s", passed, report.tests.len());
                            if report.timed_out {
                                s.push_str(" · timed out");
                            }
                            s
                        }
                    }
                }
            }
        }
    }

    fn draw_output(&mut self, frame: &mut Frame, area: Rect) {
        let Some(view) = &self.problem else { return };
        let focused = view.focus == PaneFocus::Output;
        let block = pane_block("OUTPUT", focused);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(0)])
            .split(inner);

        // Header: tabs on the left, summary on the right.
        let summary = self.run_summary(view);
        let summary_width = summary.chars().count() as u16;
        let header = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(summary_width)])
            .split(chunks[0]);
        let mut tab_spans: Vec<Span<'static>> = Vec::new();
        for (i, tab) in [OutputTab::Tests, OutputTab::Compiler, OutputTab::Stdout]
            .iter()
            .enumerate()
        {
            if i > 0 {
                tab_spans.push(Span::styled(" | ", muted()));
            }
            let style = if view.tab == *tab {
                Style::default()
                    .fg(ACCENT)
                    .add_modifier(Modifier::UNDERLINED)
            } else {
                muted()
            };
            tab_spans.push(Span::styled(tab.name().to_string(), style));
        }
        frame.render_widget(Paragraph::new(Line::from(tab_spans)), header[0]);
        frame.render_widget(
            Paragraph::new(Span::styled(summary, muted())).alignment(Alignment::Right),
            header[1],
        );

        let lines = self.output_lines(view);
        let total = lines.len();
        let max_scroll = total
            .saturating_sub(chunks[1].height as usize)
            .min(u16::MAX as usize) as u16;
        let longest = lines.iter().map(|l| l.width()).max().unwrap_or(0);
        let hmax = horizontal_limit(longest, chunks[1].width);
        let fallback_scroll = view.output_scroll.min(max_scroll);
        let (scroll, hscroll) = if let Some(v) = &mut self.problem {
            v.output_max = max_scroll;
            v.output_hmax = hmax;
            v.output_viewport_width = chunks[1].width;
            if v.output_scroll > max_scroll {
                v.output_scroll = max_scroll;
            }
            if v.output_hscroll > hmax {
                v.output_hscroll = hmax;
            }
            (v.output_scroll, v.output_hscroll)
        } else {
            (fallback_scroll, 0)
        };
        frame.render_widget(
            Paragraph::new(Text::from(lines)).scroll((scroll, hscroll)),
            chunks[1],
        );
    }

    fn output_lines(&self, view: &ProblemView) -> Vec<Line<'static>> {
        let mut lines: Vec<Line<'static>> = Vec::new();
        if let Some(err) = &view.run_error {
            lines.push(Line::from(Span::styled(err.clone(), fg(RED))));
            lines.push(Line::from(""));
        }
        let Some(report) = &view.report else {
            if view.run_error.is_none() {
                lines.push(Line::from(Span::styled(
                    "No runs yet. Press r to run visible tests.",
                    muted(),
                )));
            }
            return lines;
        };
        match view.tab {
            OutputTab::Tests => match &report.compile {
                CompileResult::Failed { .. } => {
                    lines.push(Line::from(Span::styled(
                        "Compilation failed — see the compiler tab.",
                        muted(),
                    )));
                }
                CompileResult::Ok { .. } => {
                    if report.tests.is_empty() {
                        lines.push(Line::from(Span::styled(
                            if report.timed_out {
                                "Timed out with no tests reported."
                            } else {
                                "No tests reported."
                            },
                            muted(),
                        )));
                    }
                    for test in &report.tests {
                        let (icon, color) = if test.passed {
                            ("✓", GREEN)
                        } else {
                            ("✗", RED)
                        };
                        let mut spans = vec![
                            Span::styled(icon.to_string(), fg(color)),
                            Span::raw(" "),
                            Span::styled(test.name.clone(), fg(color)),
                        ];
                        if let Some(d) = test.duration {
                            spans.push(Span::styled(format!("  {:.2}s", d.as_secs_f64()), muted()));
                        }
                        lines.push(Line::from(spans));
                        if let Some(detail) = &test.detail {
                            for dl in detail.lines() {
                                lines.push(Line::from(Span::styled(format!("  {dl}"), muted())));
                            }
                        }
                    }
                    if report.timed_out {
                        lines.push(Line::from(Span::styled(
                            "timed out — test binary was killed",
                            fg(YELLOW),
                        )));
                    }
                }
            },
            OutputTab::Compiler => {
                let text = match &report.compile {
                    CompileResult::Ok { warnings } => warnings.as_str(),
                    CompileResult::Failed { stderr } => stderr.as_str(),
                };
                if text.trim().is_empty() {
                    lines.push(Line::from(Span::styled("No compiler output.", muted())));
                } else {
                    for raw in text.lines() {
                        let style = if raw.starts_with("error") {
                            Style::default().fg(RED).add_modifier(Modifier::BOLD)
                        } else if raw.trim_start().starts_with("-->") {
                            fg(BLUE)
                        } else {
                            fg(TEXT)
                        };
                        lines.push(Line::from(Span::styled(raw.to_string(), style)));
                    }
                }
            }
            OutputTab::Stdout => {
                if report.stdout.is_empty() {
                    lines.push(Line::from(Span::styled("No stdout.", muted())));
                } else {
                    for raw in report.stdout.lines() {
                        lines.push(Line::from(Span::styled(raw.to_string(), fg(TEXT))));
                    }
                }
            }
        }
        lines
    }

    // ----------------------------------------------------------------- help

    fn draw_help(&self, frame: &mut Frame, area: Rect) {
        // Dim everything drawn so far.
        {
            let buf = frame.buffer_mut();
            for cell in buf.content.iter_mut() {
                cell.modifier.insert(Modifier::DIM);
            }
        }
        let width = ((area.width as u32 * 70) / 100).clamp(20, 84);
        let height = if width >= 50 { 13 } else { 23 };
        let width = width.min(area.width as u32) as u16;
        let height = height.min(area.height as u32) as u16;
        let x = area.x + area.width.saturating_sub(width) / 2;
        let y = area.y + area.height.saturating_sub(height) / 2;
        let panel = Rect {
            x,
            y,
            width,
            height,
        };
        frame.render_widget(Clear, panel);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(fg(FOCUS))
            .style(Style::default().bg(BG).fg(TEXT))
            .title(Span::styled(
                " KEYBINDINGS ",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ));
        let inner = block.inner(panel);
        frame.render_widget(block, panel);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(inner);

        let nav: [(&[&str], &str); 9] = [
            (&["j/k", "Ctrl+U/D"], "move / scroll"),
            (&["h", "l"], "collapse / expand"),
            (&["Enter"], "open problem"),
            (&["Tab"], "switch pane"),
            (&["g", "G"], "top / bottom"),
            (&["/"], "filter"),
            (&["Esc"], "back"),
            (&["Left", "Right"], "scroll pane"),
            (&["d"], "section guide"),
        ];
        let prob: [(&[&str], &str); 9] = [
            (&["e"], "edit in nvim"),
            (&["r"], "run visible tests"),
            (&["s"], "submit all tests"),
            (&["h"], "reveal next hint"),
            (&["n", "N"], "next / previous problem"),
            (&["R"], "reset solution to starter"),
            (&["q"], "quit"),
            (&["1/2/3", "t"], "output tabs"),
            (&["?"], "help overlay"),
        ];

        let mut lines: Vec<Line<'static>> = Vec::new();
        let two_col = inner.width >= 48;
        if two_col {
            let col_w = (inner.width as usize) / 2;
            lines.push(help_two_col_line("NAVIGATION", "PROBLEM", col_w));
            for (l, r) in nav.iter().zip(prob.iter()) {
                lines.push(help_two_col_line("", "", col_w));
                // replace the blank line just pushed with the real row
                lines.pop();
                lines.push(help_row_pair(l.0, l.1, r.0, r.1, col_w));
            }
        } else {
            lines.push(Line::from(Span::styled(
                "NAVIGATION",
                Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
            )));
            for (keys, desc) in nav.iter() {
                lines.push(help_row(keys, desc));
            }
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "PROBLEM",
                Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
            )));
            for (keys, desc) in prob.iter() {
                lines.push(help_row(keys, desc));
            }
        }
        frame.render_widget(Paragraph::new(lines), chunks[0]);

        let foot = Line::from(vec![
            Span::styled("Press ", muted()),
            key_chip("?"),
            Span::styled(" or ", muted()),
            key_chip("Esc"),
            Span::styled(" to close", muted()),
        ]);
        frame.render_widget(Paragraph::new(foot).alignment(Alignment::Center), chunks[1]);
    }

    fn draw_quit_confirm(&self, frame: &mut Frame, area: Rect) {
        // Dim everything drawn so far (including a help overlay under it).
        {
            let buf = frame.buffer_mut();
            for cell in buf.content.iter_mut() {
                cell.modifier.insert(Modifier::DIM);
            }
        }
        let width = (((area.width as u32) * 70) / 100).clamp(36, 48);
        let width = width.min(area.width as u32) as u16;
        let height = 5u16.min(area.height);
        let x = area.x + area.width.saturating_sub(width) / 2;
        let y = area.y + area.height.saturating_sub(height) / 2;
        let panel = Rect {
            x,
            y,
            width,
            height,
        };
        frame.render_widget(Clear, panel);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(fg(FOCUS))
            .style(Style::default().bg(BG).fg(TEXT))
            .title(Span::styled(
                " QUIT ",
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            ));
        let inner = block.inner(panel);
        frame.render_widget(block, panel);
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled(
                "Are you sure you want to leave?",
                Style::default().fg(TEXT),
            )),
            Line::from(vec![
                key_chip("y"),
                Span::styled(" yes  ", muted()),
                key_chip("n"),
                Span::styled(" no", muted()),
            ]),
        ];
        frame.render_widget(
            Paragraph::new(lines).alignment(Alignment::Center),
            inner,
        );
    }
}

/// Approximate wrapped line count for scroll limits (word wrap at
/// `width` columns). Exactness is not critical: it only bounds `G`.
fn wrapped_line_count(lines: &[Line<'_>], width: u16) -> usize {
    let w = (width.max(1)) as usize;
    let mut total = 0usize;
    for line in lines {
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        if text.is_empty() {
            total += 1;
            continue;
        }
        let mut count = 1usize;
        let mut cur = 0usize;
        for word in text.split(' ') {
            let wl = word.chars().count();
            let sep = if cur == 0 { 0 } else { 1 };
            if wl > w {
                if cur > 0 {
                    count += 1;
                }
                let chunks = wl.div_ceil(w);
                count += chunks - 1;
                cur = wl - (chunks - 1) * w;
            } else if cur + sep + wl <= w {
                cur += sep + wl;
            } else {
                count += 1;
                cur = wl;
            }
        }
        total += count;
    }
    total
}

fn passed_of(report: &RunReport, mode: ProblemMode) -> bool {
    if report.timed_out {
        return false;
    }
    match &report.compile {
        CompileResult::Failed { .. } => false,
        CompileResult::Ok { .. } => {
            if mode == ProblemMode::Compile {
                true
            } else {
                report.all_passed()
            }
        }
    }
}

fn draw_footer(frame: &mut Frame, area: Rect, left: Line<'static>, right: Line<'static>) {
    let right_width = right.width() as u16;
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(right_width)])
        .split(area);
    frame.render_widget(
        Paragraph::new(left).block(bar_block(Borders::TOP)),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new(right)
            .block(bar_block(Borders::TOP))
            .alignment(Alignment::Right),
        chunks[1],
    );
}

fn keys_spans(keys: &[&str]) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (i, k) in keys.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(" "));
        }
        spans.push(key_chip(k));
    }
    spans
}

fn help_row(keys: &[&str], desc: &str) -> Line<'static> {
    let mut spans = keys_spans(keys);
    let used: usize = spans.iter().map(|s| s.width()).sum();
    let target = 14usize;
    if used < target {
        spans.push(Span::raw(" ".repeat(target - used)));
    } else {
        spans.push(Span::raw(" "));
    }
    spans.push(Span::styled(desc.to_string(), muted()));
    Line::from(spans)
}

fn help_row_pair(
    lkeys: &[&str],
    ldesc: &str,
    rkeys: &[&str],
    rdesc: &str,
    col_w: usize,
) -> Line<'static> {
    let left = help_row(lkeys, ldesc);
    let left_width = left.width();
    let mut spans: Vec<Span<'static>> = left.spans.to_vec();
    if left_width < col_w {
        spans.push(Span::raw(" ".repeat(col_w - left_width)));
    }
    spans.extend(help_row(rkeys, rdesc).spans);
    Line::from(spans)
}

fn help_two_col_line(left: &str, right: &str, col_w: usize) -> Line<'static> {
    let style = Style::default().fg(MUTED).add_modifier(Modifier::BOLD);
    let mut spans = vec![Span::styled(left.to_string(), style)];
    let used = left.chars().count();
    if col_w > used {
        spans.push(Span::raw(" ".repeat(col_w - used)));
    }
    spans.push(Span::styled(right.to_string(), style));
    Line::from(spans)
}

// ------------------------------------------------------------- entry point

fn restore_terminal() {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    let _ = execute!(stdout, LeaveAlternateScreen, crossterm::cursor::Show);
}

/// Install a panic hook that restores the terminal before reporting.
fn install_panic_hook() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        original(info);
    }));
}

/// Run the TUI event loop until the user quits.
pub fn run(content: Content, progress: Progress) -> io::Result<()> {
    install_panic_hook();
    enable_raw_mode()?;
    let mut stdout: Stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::new(content, progress);
    let result = event_loop(&mut terminal, &mut app);
    restore_terminal();
    let _ = terminal.show_cursor();
    result
}

fn event_loop(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App) -> io::Result<()> {
    loop {
        if app.take_pending_edit() {
            run_editor(terminal, app)?;
            let _ = terminal.clear();
            continue;
        }
        app.poll_run();
        terminal.draw(|f| app.draw(f))?;
        if app.should_quit {
            break;
        }
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                app.handle_key(key);
            }
        }
    }
    Ok(())
}

/// Error shown when neither `nvim` nor `nano` is on `PATH`.
const NO_EDITOR_ERROR: &str = "no editor found on PATH: install nvim or nano to edit solutions";

/// Whether `path` is a regular file that can be executed (on Unix, at
/// least one execute permission bit must be set).
fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Find an executable named `name` in the `PATH`-style `path`, returning
/// the first match.
pub fn find_in_path(name: &str, path: &OsStr) -> Option<PathBuf> {
    std::env::split_paths(path).find_map(|dir| {
        let candidate = dir.join(name);
        is_executable_file(&candidate).then_some(candidate)
    })
}

/// The editor to use for a given `PATH`: `nvim` if present, else `nano`,
/// else an error. `$EDITOR` is intentionally ignored.
pub fn select_editor(path: &OsStr) -> Result<PathBuf, String> {
    find_in_path("nvim", path)
        .or_else(|| find_in_path("nano", path))
        .ok_or_else(|| NO_EDITOR_ERROR.to_string())
}

fn editor_from_env() -> Result<PathBuf, String> {
    match std::env::var_os("PATH") {
        Some(path) => select_editor(&path),
        None => Err(NO_EDITOR_ERROR.to_string()),
    }
}

fn run_editor(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App) -> io::Result<()> {
    let Some(path) = app.editor_target() else {
        return Ok(());
    };
    let editor = match editor_from_env() {
        Ok(editor) => editor,
        Err(e) => {
            app.after_editor(Some(e));
            return Ok(());
        }
    };
    let _ = disable_raw_mode();
    let _ = execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        crossterm::cursor::Show
    );
    let status = std::process::Command::new(&editor).arg(&path).status();
    let spawn_error = match status {
        Ok(_) => None,
        Err(e) => Some(format!("could not launch editor ({}): {e}", editor.display())),
    };
    enable_raw_mode()?;
    execute!(terminal.backend_mut(), EnterAlternateScreen)?;
    let _ = terminal.hide_cursor();
    app.after_editor(spawn_error);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "learn-rust-editor-test-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_file(dir: &Path, name: &str, executable: bool) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, b"fake\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if executable { 0o755 } else { 0o644 };
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let _ = executable;
        path
    }

    #[test]
    fn find_in_path_finds_executable_and_skips_non_executable() {
        let dir = temp_dir("find");
        #[cfg(unix)]
        {
            // A non-executable file must not be picked up.
            make_file(&dir, "nvim", false);
            let path = std::env::join_paths([&dir]).unwrap();
            assert_eq!(find_in_path("nvim", &path), None);

            let exe = make_file(&dir, "nvim", true);
            assert_eq!(find_in_path("nvim", &path), Some(exe.clone()));

            // First matching directory on PATH wins.
            let other = temp_dir("find-other");
            let other_exe = make_file(&other, "nvim", true);
            let joined = std::env::join_paths([&other, &dir]).unwrap();
            assert_eq!(find_in_path("nvim", &joined), Some(other_exe));
            let _ = std::fs::remove_dir_all(&other);
            assert_eq!(exe.file_name().unwrap(), "nvim");
        }
        #[cfg(not(unix))]
        {
            let exe = make_file(&dir, "nvim", true);
            let path = std::env::join_paths([&dir]).unwrap();
            assert_eq!(find_in_path("nvim", &path), Some(exe));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn select_editor_prefers_nvim_then_falls_back_to_nano() {
        let dir = temp_dir("select");
        let nano = make_file(&dir, "nano", true);
        let path = std::env::join_paths([&dir]).unwrap();
        assert_eq!(select_editor(&path).unwrap(), nano);

        let nvim = make_file(&dir, "nvim", true);
        assert_eq!(select_editor(&path).unwrap(), nvim);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn select_editor_errors_when_neither_editor_exists() {
        let dir = temp_dir("none");
        let path = std::env::join_paths([&dir]).unwrap();
        let err = select_editor(&path).unwrap_err();
        assert!(err.contains("nvim"), "{err}");
        assert!(err.contains("nano"), "{err}");

        // Empty PATH also yields an error, not a bogus match.
        assert!(select_editor(OsStr::new("")).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
