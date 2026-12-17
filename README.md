# learn-rust

`learn-rust` is a terminal app for learning Rust syntax by solving small problems. It shows a statement and starter code, lets you edit the solution in your own editor, and compiles it with `rustc` so you see the real compiler diagnostics and test results. The curriculum ships with the repo: 147 problems in 22 sections, grouped into 4 tracks under `sections/`.

## Requirements

- A Rust toolchain (`cargo` and `rustc` on `PATH`). The app shells out to `rustc` to compile and run every solution, so `rustc` must stay available at run time.
- A terminal for the TUI.
- `nvim` for editing solutions from inside the TUI (falls back to `nano` when `nvim` is not on `PATH`; `$EDITOR` is ignored).

## Running

From the repo root:

```sh
cargo run
```

Or install the binary and run it from anywhere:

```sh
cargo install --path .
learn-rust
```

The app finds its content root in this order:

- `--root <path>` (a global flag, accepted before or after a subcommand)
- the `LEARN_RUST_ROOT` environment variable
- the nearest ancestor directory of the current directory that contains a `sections/` directory

If none of these point at a directory with `sections/`, the app exits with an error telling you to pass `--root` or set `LEARN_RUST_ROOT`.

## CLI

With no subcommand, `learn-rust` launches the terminal UI.

### `learn-rust list [--json]`

Lists every track, section and problem with its difficulty, kind, mode, optional time estimate, and your progress marker (`[x]` passed, `[~]` attempted, `[ ]` todo). With `--json` it prints machine-readable JSON instead: tracks (`id`, `title`, `description`, and nested `sections`) plus a flattened top-level `sections` list for convenience; each section has `id`, `title`, `description`, and problems with `id`, `key`, `title`, `difficulty`, `kind`, `mode`, `minutes`, `status`, `attempts`, and `last_run`.

### `learn-rust run <section/problem> [--submit]`

Runs one problem. The target is `<section-id>/<problem-id>`; a bare problem id also works when it is unambiguous. If the solution file does not exist yet, it is created from the problem's `starter.rs` first (and that creation is printed). Compiler warnings and errors are shown verbatim.

`--submit` includes hidden tests: the harness is compiled with `--cfg hidden`, so tests guarded by `#[cfg(hidden)]` run too. A normal run skips them.

Exit codes for `run`:

- `0` — the problem passed (for `mode = "compile"`, the solution compiled)
- `1` — tests failed, or the test binary timed out after 5 seconds and was killed
- `2` — compilation failed (rustc's stderr is printed verbatim), or a usage/content error such as an unknown problem

### `learn-rust verify`

Checks every problem against its `reference.rs` and `starter.rs` (see "Content format" below), prints one `ok`/`FAIL` line per problem plus a summary such as `123 problems checked, 0 failed`, and exits `1` if any problem fails.

## TUI

The home screen is a problem tree grouped by track, then section, on the left (with per-track and per-section solved counts and an overall solved bar; the first track and its first section start expanded, everything else collapsed) and a preview on the right — the selected section's guide when a section row is selected, or the selected problem's title, difficulty, status, attempts, and statement. Problem rows carry a colored kind marker before the title: `(I)` implement (blue), `(F)` fix (magenta), `(O)` optimize (cyan); the preview and problem header show the kind name as a chip. The problem screen shows the statement (with hints you reveal one at a time) on the left, your read-only solution code on top right, and run output on the bottom right in `tests` / `compiler` / `stdout` tabs. Code is edited in `nvim` (falling back to `nano` when `nvim` is not on `PATH`; `$EDITOR` is ignored) with `e`; runs happen on a worker thread so the UI stays responsive.

Each section can ship an optional `guide.md`, a markdown page explaining the topic. Press `d` on a section or problem row (or on the problem screen) to open its full-screen, scrollable guide; `Esc` returns to where you came from. Sections without a guide show a placeholder.

Press `?` anywhere for the in-app keybinding overlay (`?` or `Esc` closes it).

Pressing `q` or `Ctrl-C` anywhere (including with the help overlay open) does not quit immediately: it opens a centred confirmation modal over the dimmed screen. `y` / `Y` confirms and exits, `n` / `N` / `Esc` cancels, and every other key is ignored while the modal is open.

Everywhere:

- `q` or `Ctrl-C` — quit (asks for confirmation first)
- `?` — toggle the help overlay
- `Esc` — close help, clear the home filter, or go back (problem screen)

Home screen:

- `j` / `k` or `↑` / `↓` — move in the focused pane (tree selection, or preview scroll after `Tab`)
- `Tab` / `Shift-Tab` — switch focus between the tree and the preview
- `h` / `←` — collapse the selected track or section (on a problem row, collapses its section)
- `l` / `→` — expand the selected track or section
- `Enter` — open the selected problem (on a track or section row, toggles expand/collapse)
- `d` — open the guide for the selected section (or the section of the selected problem)
- `e` — open the previewed problem and edit it in `nvim` (or `nano` if `nvim` is not on `PATH`); unavailable on section rows, where the guide is previewed
- `r` — open the previewed problem and run its visible tests; unavailable on section rows
- `g` / `G` — jump to the top / bottom of the focused pane
- `Ctrl+D` / `Ctrl+U` — scroll the preview pane down / up by half a page, without switching focus from the tree
- `/` — filter problems by track or section title/id, or problem title/id (see below)

Filter (`/` on the home screen): typing narrows the tree to matching problems, `↑`/`↓` move within the results, `Backspace` deletes, `Enter` confirms and keeps the filter, and `Esc` cancels and clears it. With a confirmed filter active, `Esc` on the home screen clears it.

Problem screen:

- `Esc` — back to the home screen
- `Tab` / `Shift-Tab` — cycle pane focus: statement → code → output (and back)
- `j` / `k` or `↑` / `↓` — scroll the focused pane by one line
- `g` / `G` — jump to the top / bottom of the focused pane
- `←` / `→` — scroll the focused code or output pane horizontally, 4 columns per press, clamped so the longest line can just reach the pane edge; no effect when the statement pane is focused
- `h` — reveal the next hint
- `e` — edit the solution in `nvim` (or `nano` if `nvim` is not on `PATH`; the code pane itself is read-only, and the file is reloaded afterwards)
- `r` — run the visible tests
- `s` — submit: run including hidden tests (`--cfg hidden`)
- `d` — open the guide for this problem's section
- `n` / `N` — next / previous problem
- `R` — reset the solution to the starter code, after confirmation (`y`/`Y`/`Enter` confirm, `n`/`N`/`Esc` cancel)

Guide screen:

- `j` / `k` or `↑` / `↓` — scroll the guide by one line
- `Ctrl+D` / `Ctrl+U` — scroll the guide down / up by half a page
- `g` / `G` — jump to the top / bottom of the guide
- `Esc` — close the guide and return to the previous screen (home or problem)

Output pane (problem screen):

- `1` — `tests` tab
- `2` — `compiler` tab (rustc's stderr, verbatim)
- `3` — `stdout` tab
- `t` — cycle through the three tabs

Switching tabs resets the output pane's horizontal scroll. A compile failure automatically selects the `compiler` tab.

## How a solution is checked

Your answer for a problem lives at `solutions/<section-id>/<problem-id>.rs` under the content root. Opening a problem in the TUI or running it from the CLI creates that file from the problem's `starter.rs` the first time.

Each run generates a small harness at `.learn-rust/tmp/<section-id>-<problem-id>/harness.rs` containing two `include!` lines — your solution file and the problem's `tests.rs` (when present) — with absolute paths, so tests call your items by their plain names. The harness is compiled with:

```sh
rustc --edition 2021 --test --color never
```

plus `--cfg hidden` for a submit run. The resulting test binary is run single-threaded (`--test-threads=1`) with a **5 second timeout**; if it overruns, it is killed and the run counts as failed. Compiler stderr is never reformatted or truncated — for compile-mode problems, the borrow-checker diagnostics are the lesson.

Progress is stored in `.learn-rust/progress.json` (format version 1): per problem, a status of `todo`, `attempted`, or `passed`, an attempt count, and the last-run timestamp (RFC 3339, UTC). `passed` is sticky — a later failing run does not downgrade it.

## Content format

Content lives under `sections/`, ordered by the `NN-` directory prefixes at every level: tracks group sections, and sections group problems. Tracks are purely organisational — they do not appear in problem keys (`<section-id>/<problem-id>`) or in solution paths (`solutions/<section-id>/<problem-id>.rs`), so existing solutions and progress entries keep working unchanged.

```text
sections/
  01-rust-syntax/
    track.toml
    01-basics/
      section.toml
      guide.md       (optional)
      01-make-it-mutable/
        problem.toml
        problem.md
        starter.rs
        tests.rs
        reference.rs
        hints.md
```

- `track.toml` — `id`, `title`, and `description` for the track. The `id` is the directory name without the `NN-` prefix. A missing or malformed `track.toml` is a startup error.
- `section.toml` — `id`, `title`, and `description` for the section. The `id` is the directory name without the `NN-` prefix.
- `guide.md` — optional markdown guide for the section, rendered in the TUI on the section preview and on the full-screen guide page (`d`). Uses the same markdown subset as `problem.md` (headings, paragraphs, fenced code, lists, blockquotes, inline code/bold/italic, `---`). A leading H1 matching the section title is dropped. Absent or empty means the guide page shows a placeholder.
- `problem.toml` — `id`, `title`, `difficulty` (`easy`, `medium`, or `hard`), `kind` (`implement`, `fix`, or `optimize`; defaults to `implement`), `mode` (below), and an optional `minutes` estimate.
- `problem.md` — the problem statement, rendered in the TUI (an absent file means an empty statement).
- `starter.rs` — the starting code. Copied to `solutions/<section-id>/<problem-id>.rs` on first open/run, and used to reset a solution (`R` in the TUI).
- `tests.rs` — the tests compiled together with your solution. Optional in general (compile-mode problems may omit it); every problem in the current curriculum ships one.
- `reference.rs` — a known-good solution. `learn-rust verify` runs every problem against it.
- `hints.md` — optional. Split into individual hints on `## ` headings; the TUI reveals them one at a time with `h`.

`kind` in `problem.toml`:

- `kind = "implement"` (the default when omitted) — the starter is incomplete; write the implementation. 117 current problems use this kind.
- `kind = "fix"` — the starter is already complete code containing a bug; read the code and fix it. 24 current problems use this kind, including 6 in compile mode.
- `kind = "optimize"` — the starter is complete and correct but too slow; improve its complexity while keeping behavior. Tests include a timing-budget test. 6 current problems use this kind.

`mode` in `problem.toml`:

- `mode = "test"` (the default when omitted) — the solution is compiled together with `tests.rs`; it passes only if compilation succeeds and every test passes. Of the 147 current problems, 141 are test mode.
- `mode = "compile"` — only compilation matters: the solution passes if it compiles, regardless of test outcomes. These are usually problems where the starter contains a borrow-checker/lifetime error you must fix. 6 current problems use this mode.

`learn-rust verify` enforces, for every problem: `reference.rs` compiles and (in test mode) passes all tests; in test mode `starter.rs` compiles but does not pass every test; in compile mode `starter.rs` fails to compile. For optimize problems the starter fails the timing-budget test.

## Curriculum

147 problems in 22 sections across 4 tracks (141 test mode, 6 compile mode; 117 implement, 24 fix, 6 optimize):

Rust Syntax (`rust-syntax`):

- Basics — 8 problems
- Ownership — 7 problems
- Borrowing — 6 problems
- Structs & Methods — 6 problems
- Enums & Pattern Matching — 6 problems
- Option & Result — 7 problems
- String & &str — 7 problems
- Iterators & Closures — 8 problems
- Traits & Generics — 7 problems
- Lifetimes — 5 problems
- Error Handling — 6 problems

Data Structures (`data-structures`):

- Arrays & Slices — 7 problems
- HashMaps & HashSets — 7 problems
- Stacks & Queues — 7 problems
- Linked Lists — 6 problems
- Binary Trees — 6 problems

Simple Algorithms (`simple-algorithms`):

- Warm-up Algorithms — 8 problems
- Sorting — 6 problems
- Two Pointers — 6 problems

Advanced Algorithms (`advanced-algorithms`):

- Recursion — 7 problems
- Graphs — 7 problems
- Dynamic Programming — 7 problems

## Design mockups

`design/` holds the approved static HTML mockups the TUI was built from (`index.html`, `01-home.html`, `02-problem.html`, `03-compile-error.html`, `04-help.html`, plus `style.css`). No build step — open `design/index.html` in a browser.
