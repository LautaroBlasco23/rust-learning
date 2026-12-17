//! Discovery and parsing of problem content on disk.
//!
//! Layout under the content root:
//!
//! ```text
//! sections/
//!   01-rust-syntax/
//!     track.toml
//!     01-basics/
//!       section.toml
//!       guide.md          (optional)
//!       01-make-it-mutable/
//!         problem.toml
//!         problem.md
//!         starter.rs
//!         tests.rs
//!         reference.rs
//!         hints.md          (optional)
//! ```
//!
//! Ordering comes from the `NN-` directory prefix at every level. The
//! learner's answers live in `solutions/<section-id>/<problem-id>.rs`
//! under the same root (tracks do not appear in solution paths or in
//! problem keys, which stay `"<section-id>/<problem-id>"`).

use serde::Deserialize;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Errors that can occur while discovering content.
#[derive(Debug)]
pub enum ContentError {
    /// An I/O error while reading a content file.
    Io(std::io::Error),
    /// A TOML file could not be read or parsed.
    Parse { path: PathBuf, message: String },
    /// No `sections/` directory exists under the given root.
    MissingSections(PathBuf),
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContentError::Io(e) => write!(f, "{e}"),
            ContentError::Parse { path, message } => {
                write!(f, "failed to parse {}: {message}", path.display())
            }
            ContentError::MissingSections(path) => {
                write!(f, "no sections/ directory found under {}", path.display())
            }
        }
    }
}

impl std::error::Error for ContentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ContentError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ContentError {
    fn from(e: std::io::Error) -> Self {
        ContentError::Io(e)
    }
}

/// Difficulty of a problem, from `problem.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
        };
        write!(f, "{s}")
    }
}

/// What kind of exercise a problem is, from `problem.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProblemKind {
    /// Write the implementation from an incomplete starter.
    #[default]
    Implement,
    /// Read an already-written implementation and fix its bug.
    Fix,
    /// Read a correct but slow implementation and make it faster.
    Optimize,
}

impl fmt::Display for ProblemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ProblemKind::Implement => "implement",
            ProblemKind::Fix => "fix",
            ProblemKind::Optimize => "optimize",
        };
        write!(f, "{s}")
    }
}

/// How a problem is judged, from `problem.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProblemMode {
    /// The solution is compiled together with `tests.rs` and the tests run.
    #[default]
    Test,
    /// Only compilation matters: the solution must compile (or, for the
    /// starter, must *fail* to compile).
    Compile,
}

impl fmt::Display for ProblemMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ProblemMode::Test => "test",
            ProblemMode::Compile => "compile",
        };
        write!(f, "{s}")
    }
}

/// A track: a group of sections under `sections/<NN>-<id>/`.
#[derive(Debug, Clone)]
pub struct Track {
    /// Slug from `track.toml`, equal to the directory name without `NN-`.
    pub id: String,
    pub title: String,
    /// One-line description from `track.toml`.
    pub description: String,
    /// The track directory.
    pub dir: PathBuf,
    /// Sections in directory order.
    pub sections: Vec<Section>,
}

/// A section: a directory of problems under
/// `sections/<NN>-<track>/<NN>-<id>/`.
#[derive(Debug, Clone)]
pub struct Section {
    /// Slug from `section.toml`, equal to the directory name without `NN-`.
    pub id: String,
    pub title: String,
    /// One-line description from `section.toml`.
    pub description: String,
    /// Contents of `guide.md` (empty when the file is absent).
    pub guide: String,
    /// The section directory.
    pub dir: PathBuf,
    /// Problems in directory order.
    pub problems: Vec<Problem>,
}

impl Section {
    /// Whether the section has a non-empty guide.
    pub fn has_guide(&self) -> bool {
        !self.guide.trim().is_empty()
    }
}

/// A single problem.
#[derive(Debug, Clone)]
pub struct Problem {
    /// Slug from `problem.toml`.
    pub id: String,
    /// Slug of the owning section.
    pub section_id: String,
    pub title: String,
    pub difficulty: Difficulty,
    pub kind: ProblemKind,
    pub mode: ProblemMode,
    /// Optional time estimate in minutes.
    pub minutes: Option<u64>,
    /// The problem directory.
    pub dir: PathBuf,
    /// Contents of `problem.md` (empty when the file is absent).
    pub statement: String,
    /// Hints from `hints.md`, split on `## ` headings.
    pub hints: Vec<String>,
}

impl Problem {
    /// Unique key `"<section-id>/<problem-id>"`.
    pub fn key(&self) -> String {
        format!("{}/{}", self.section_id, self.id)
    }

    /// Where the learner's answer for this problem lives:
    /// `<root>/solutions/<section-id>/<problem-id>.rs`.
    pub fn solution_path(&self, root: &Path) -> PathBuf {
        root.join("solutions")
            .join(&self.section_id)
            .join(format!("{}.rs", self.id))
    }

    /// `<problem dir>/starter.rs`.
    pub fn starter_path(&self) -> PathBuf {
        self.dir.join("starter.rs")
    }

    /// `<problem dir>/tests.rs`.
    pub fn tests_path(&self) -> PathBuf {
        self.dir.join("tests.rs")
    }

    /// `<problem dir>/reference.rs`.
    pub fn reference_path(&self) -> PathBuf {
        self.dir.join("reference.rs")
    }
}

/// All discovered content, in directory order.
#[derive(Debug, Clone)]
pub struct Content {
    /// The root that was passed to [`Content::discover`].
    pub root: PathBuf,
    /// Tracks in directory order. Also reachable via [`Content::tracks`].
    pub tracks: Vec<Track>,
    /// Every section, flattened across tracks in presentation order.
    /// Kept for callers that do not care about track grouping.
    pub sections: Vec<Section>,
}

impl Content {
    /// Discover tracks, sections and problems under `<root>/sections/`.
    ///
    /// Directories are visited in name order at every level, so the
    /// `NN-` prefixes define the presentation order. Non-directories
    /// and hidden entries are skipped. A missing or malformed
    /// `track.toml` (like `section.toml` / `problem.toml`) is an error.
    pub fn discover(root: &Path) -> Result<Content, ContentError> {
        let sections_dir = root.join("sections");
        if !sections_dir.is_dir() {
            return Err(ContentError::MissingSections(root.to_path_buf()));
        }

        let mut tracks = Vec::new();
        for track_dir in sorted_dirs(&sections_dir)? {
            let raw_track: RawTrack = parse_toml(&track_dir.join("track.toml"))?;
            let mut sections = Vec::new();
            for section_dir in sorted_dirs(&track_dir)? {
                let raw: RawSection = parse_toml(&section_dir.join("section.toml"))?;
                let guide =
                    fs::read_to_string(section_dir.join("guide.md")).unwrap_or_default();
                let mut problems = Vec::new();
                for problem_dir in sorted_dirs(&section_dir)? {
                    let raw_problem: RawProblem =
                        parse_toml(&problem_dir.join("problem.toml"))?;
                    let statement =
                        fs::read_to_string(problem_dir.join("problem.md")).unwrap_or_default();
                    let hints_raw =
                        fs::read_to_string(problem_dir.join("hints.md")).unwrap_or_default();
                    problems.push(Problem {
                        id: raw_problem.id,
                        section_id: raw.id.clone(),
                        title: raw_problem.title,
                        difficulty: raw_problem.difficulty,
                        kind: raw_problem.kind.unwrap_or_default(),
                        mode: raw_problem.mode.unwrap_or_default(),
                        minutes: raw_problem.minutes,
                        dir: problem_dir,
                        statement,
                        hints: split_hints(&hints_raw),
                    });
                }
                sections.push(Section {
                    id: raw.id,
                    title: raw.title,
                    description: raw.description,
                    guide,
                    dir: section_dir,
                    problems,
                });
            }
            tracks.push(Track {
                id: raw_track.id,
                title: raw_track.title,
                description: raw_track.description,
                dir: track_dir,
                sections,
            });
        }
        let sections: Vec<Section> = tracks
            .iter()
            .flat_map(|t| t.sections.iter().cloned())
            .collect();
        Ok(Content {
            root: root.to_path_buf(),
            tracks,
            sections,
        })
    }

    /// Tracks in presentation order.
    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    /// Find a problem by key `"<section-id>/<problem-id>"`.
    ///
    /// A bare problem id is also accepted when it is unambiguous.
    pub fn find(&self, key: &str) -> Option<(&Section, &Problem)> {
        if let Some((section_id, problem_id)) = key.split_once('/') {
            return self
                .sections
                .iter()
                .find(|s| s.id == section_id)
                .and_then(|s| {
                    s.problems
                        .iter()
                        .find(|p| p.id == problem_id)
                        .map(|p| (s, p))
                });
        }
        let mut found = None;
        for section in &self.sections {
            for problem in &section.problems {
                if problem.id == key {
                    if found.is_some() {
                        return None; // ambiguous bare id
                    }
                    found = Some((section, problem));
                }
            }
        }
        found
    }

    /// Iterate over every problem, in presentation order.
    pub fn problems(&self) -> impl Iterator<Item = &Problem> {
        self.sections.iter().flat_map(|s| s.problems.iter())
    }
}

#[derive(Debug, Deserialize)]
struct RawTrack {
    id: String,
    title: String,
    #[serde(default)]
    description: String,
}

#[derive(Debug, Deserialize)]
struct RawSection {
    id: String,
    title: String,
    #[serde(default)]
    description: String,
}

#[derive(Debug, Deserialize)]
struct RawProblem {
    id: String,
    title: String,
    difficulty: Difficulty,
    #[serde(default)]
    kind: Option<ProblemKind>,
    #[serde(default)]
    mode: Option<ProblemMode>,
    #[serde(default)]
    minutes: Option<u64>,
}

fn parse_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, ContentError> {
    let text = fs::read_to_string(path).map_err(|e| ContentError::Parse {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    toml::from_str(&text).map_err(|e| ContentError::Parse {
        path: path.to_path_buf(),
        message: e.to_string(),
    })
}

/// Immediate subdirectories of `dir`, sorted by name, skipping hidden ones.
fn sorted_dirs(dir: &Path) -> Result<Vec<PathBuf>, ContentError> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            dirs.push(path);
        }
    }
    dirs.sort();
    Ok(dirs)
}

/// Split `hints.md` into individual hints on `## ` headings.
///
/// The heading line itself is a separator and is not part of the hint
/// text; any preamble before the first heading is dropped. A file with
/// no headings is treated as a single hint.
fn split_hints(md: &str) -> Vec<String> {
    let mut hints = Vec::new();
    let mut current: Option<Vec<&str>> = None;
    for line in md.lines() {
        if line.starts_with("## ") {
            if let Some(lines) = current.take() {
                push_hint(&mut hints, &lines);
            }
            current = Some(Vec::new());
        } else if let Some(lines) = current.as_mut() {
            lines.push(line);
        }
    }
    match current {
        Some(lines) => push_hint(&mut hints, &lines),
        None => push_hint(&mut hints, &md.lines().collect::<Vec<_>>()),
    }
    hints
}

fn push_hint(hints: &mut Vec<String>, lines: &[&str]) {
    let text = lines.join("\n").trim().to_string();
    if !text.is_empty() {
        hints.push(text);
    }
}
