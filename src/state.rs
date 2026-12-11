//! Learner progress, persisted as JSON.
//!
//! Stored at `<root>/.learn-rust/progress.json` with a `version` field,
//! per-problem status, attempt count and last-run timestamp (RFC 3339,
//! UTC).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Current on-disk format version.
pub const PROGRESS_VERSION: u32 = 1;

/// Status of a single problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Never run.
    #[default]
    Todo,
    /// Run at least once, never passed.
    Attempted,
    /// Passed at least once. Sticky: a later failing run does not
    /// downgrade a passed problem.
    Passed,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Status::Todo => "todo",
            Status::Attempted => "attempted",
            Status::Passed => "passed",
        };
        write!(f, "{s}")
    }
}

/// Progress for one problem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProblemProgress {
    pub status: Status,
    /// How many times the problem has been run.
    pub attempts: u32,
    /// Last run time as an RFC 3339 UTC timestamp, if ever run.
    #[serde(default)]
    pub last_run: Option<String>,
}

impl Default for ProblemProgress {
    fn default() -> Self {
        ProblemProgress {
            status: Status::Todo,
            attempts: 0,
            last_run: None,
        }
    }
}

/// All learner progress.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Progress {
    pub version: u32,
    #[serde(default)]
    pub problems: BTreeMap<String, ProblemProgress>,
}

impl Default for Progress {
    fn default() -> Self {
        Progress {
            version: PROGRESS_VERSION,
            problems: BTreeMap::new(),
        }
    }
}

impl Progress {
    /// Path of the progress file: `<root>/.learn-rust/progress.json`.
    pub fn path(root: &Path) -> PathBuf {
        root.join(".learn-rust").join("progress.json")
    }

    /// Load progress from `<root>/.learn-rust/progress.json`.
    ///
    /// A missing file yields default (empty) progress.
    pub fn load(root: &Path) -> io::Result<Progress> {
        let path = Self::path(root);
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Progress::default()),
            Err(e) => Err(e),
        }
    }

    /// Save progress to `<root>/.learn-rust/progress.json`, creating
    /// parent directories as needed.
    pub fn save(&self, root: &Path) -> io::Result<()> {
        let path = Self::path(root);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(&path, text)
    }

    /// Status of a problem key, `Todo` if never run.
    pub fn status(&self, key: &str) -> Status {
        self.problems.get(key).map(|p| p.status).unwrap_or_default()
    }

    /// Record a run: bumps the attempt count and last-run timestamp, and
    /// updates the status (`Passed` is sticky).
    pub fn record_run(&mut self, key: &str, passed: bool) {
        let entry = self.problems.entry(key.to_string()).or_default();
        entry.attempts += 1;
        entry.last_run = Some(now_rfc3339());
        if passed {
            entry.status = Status::Passed;
        } else if entry.status != Status::Passed {
            entry.status = Status::Attempted;
        }
    }
}

/// Current time as an RFC 3339 UTC timestamp (`2026-12-11T12:34:56Z`).
///
/// Implemented by hand (civil-from-days) to avoid a date/time dependency.
fn now_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_rfc3339(secs)
}

fn format_rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let (hour, minute, second) = (tod / 3600, (tod % 3600) / 60, tod % 60);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Days since 1970-01-01 -> (year, month, day). Howard Hinnant's algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if month <= 2 { y + 1 } else { y }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_conversion() {
        assert_eq!(format_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_rfc3339(1_700_000_000), "2023-11-14T22:13:20Z");
    }
}
