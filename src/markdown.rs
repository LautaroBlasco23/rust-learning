//! A small markdown renderer producing `ratatui` text — no external
//! markdown crate.
//!
//! Covers headings (`#` … `######`), paragraphs, fenced code blocks,
//! bullet (`-`, `*`, `+`) and numbered (`1.`) lists, blockquotes, inline
//! code, bold (`**…**`) and italic (`*…*` / `_…_`). Anything else is
//! rendered as plain paragraph text. Lines are not wrapped here; the TUI
//! is expected to wrap paragraphs itself.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};

/// Render a problem statement, dropping a leading H1 that merely repeats
/// the problem `title` (the UI already shows the title itself, so keeping
/// it would print the title twice). The comparison is trimmed and
/// case-insensitive; a leading heading that does not match — or is not an
/// H1 — is kept.
pub fn render_problem_statement(md: &str, title: &str) -> Text<'static> {
    let lines: Vec<&str> = md.lines().collect();
    let first = lines.iter().position(|l| !l.trim().is_empty());
    let start = match first {
        Some(idx) if is_matching_h1(lines[idx], title) => idx + 1,
        _ => 0,
    };
    render(&lines[start..].join("\n"))
}

fn is_matching_h1(line: &str, title: &str) -> bool {
    match heading(line.trim()) {
        Some((1, text)) => {
            text.trim().to_lowercase() == title.trim().to_lowercase()
        }
        _ => false,
    }
}

/// Render markdown source into styled `ratatui` text.
pub fn render(md: &str) -> Text<'static> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let mut in_fence = false;

    macro_rules! flush_paragraph {
        () => {
            if !paragraph.is_empty() {
                let text = paragraph.join(" ");
                lines.push(Line::from(parse_inline(text.trim(), Style::default())));
                paragraph.clear();
            }
        };
    }

    for raw in md.lines() {
        let line = raw.trim_end();

        if line.trim_start().starts_with("```") {
            flush_paragraph!();
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            lines.push(Line::from(Span::styled(
                line.to_string(),
                Style::default().fg(Color::Rgb(0xa5, 0xd6, 0xff)),
            )));
            continue;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush_paragraph!();
            continue;
        }

        // Headings.
        if let Some((level, text)) = heading(trimmed) {
            flush_paragraph!();
            let style = if level == 1 {
                Style::default()
                    .fg(Color::Rgb(0xe6, 0xed, 0xf3))
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(Color::Rgb(0xf0, 0x88, 0x3e))
                    .add_modifier(Modifier::BOLD)
            };
            lines.push(Line::from(parse_inline(text, style)));
            continue;
        }

        // Blockquote.
        if let Some(text) = trimmed.strip_prefix('>') {
            flush_paragraph!();
            let text = text.trim();
            let mut spans = vec![Span::styled(
                "> ",
                Style::default().fg(Color::Rgb(0x8b, 0x94, 0x9e)),
            )];
            spans.extend(parse_inline(
                text,
                Style::default()
                    .fg(Color::Rgb(0x8b, 0x94, 0x9e))
                    .add_modifier(Modifier::ITALIC),
            ));
            lines.push(Line::from(spans));
            continue;
        }

        // Bullet list item.
        if let Some(text) = bullet_item(trimmed) {
            flush_paragraph!();
            let mut spans = vec![Span::styled(
                "  •  ",
                Style::default().fg(Color::Rgb(0xf0, 0x88, 0x3e)),
            )];
            spans.extend(parse_inline(text, Style::default()));
            lines.push(Line::from(spans));
            continue;
        }

        // Numbered list item.
        if let Some((marker, text)) = numbered_item(trimmed) {
            flush_paragraph!();
            let mut spans = vec![Span::raw(format!("  {marker} "))];
            spans.extend(parse_inline(text, Style::default()));
            lines.push(Line::from(spans));
            continue;
        }

        // Horizontal rule.
        if trimmed == "---" || trimmed == "***" {
            flush_paragraph!();
            lines.push(Line::from(Span::styled(
                "─".repeat(20),
                Style::default().fg(Color::Rgb(0x8b, 0x94, 0x9e)),
            )));
            continue;
        }

        paragraph.push(trimmed);
    }
    flush_paragraph!();

    if in_fence {
        // Unterminated fence: lines were already emitted as code.
    }
    Text::from(lines)
}

/// `# text` … `###### text` -> (level, text).
fn heading(line: &str) -> Option<(usize, &str)> {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
        Some((hashes, line[hashes..].trim()))
    } else {
        None
    }
}

fn bullet_item(line: &str) -> Option<&str> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return Some(rest);
        }
    }
    None
}

/// `12. text` -> ("12.", "text").
fn numbered_item(line: &str) -> Option<(&str, &str)> {
    let digits: usize = line.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && line[digits..].starts_with(". ") {
        Some((&line[..=digits], line[digits + 2..].trim()))
    } else {
        None
    }
}

/// Parse inline markup (`code`, **bold**, *italic*, _italic_) into spans
/// on top of `base` style.
fn parse_inline(text: &str, base: Style) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let mut spans = Vec::new();
    let mut buf = String::new();
    let (mut bold, mut italic, mut code) = (false, false, false);

    let style = |bold: bool, italic: bool, code: bool| {
        let mut s = base;
        if bold {
            s = s.add_modifier(Modifier::BOLD);
        }
        if italic {
            s = s.add_modifier(Modifier::ITALIC);
        }
        if code {
            s = s.fg(Color::Rgb(0xa5, 0xd6, 0xff));
        }
        s
    };
    macro_rules! flush {
        () => {
            if !buf.is_empty() {
                spans.push(Span::styled(
                    std::mem::take(&mut buf),
                    style(bold, italic, code),
                ));
            }
        };
    }

    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let prev_ok = i == 0 || chars[i - 1].is_whitespace();
        match c {
            '`' => {
                flush!();
                code = !code;
                i += 1;
            }
            '*' if !code && next == Some('*') => {
                flush!();
                bold = !bold;
                i += 2;
            }
            '*' if !code => {
                flush!();
                italic = !italic;
                i += 1;
            }
            '_' if !code && prev_ok && next.is_some_and(|n| !n.is_whitespace()) => {
                // _italic_ only when a closing _ follows at a word edge,
                // so snake_case identifiers stay plain.
                let closing = (i + 1..chars.len()).find(|&j| {
                    chars[j] == '_'
                        && (j + 1 >= chars.len()
                            || chars[j + 1].is_whitespace()
                            || chars[j + 1].is_ascii_punctuation())
                });
                if closing.is_some() {
                    flush!();
                    italic = !italic;
                } else {
                    buf.push(c);
                }
                i += 1;
            }
            _ => {
                buf.push(c);
                i += 1;
            }
        }
    }
    flush!();
    if spans.is_empty() {
        spans.push(Span::styled(String::new(), base));
    }
    spans
}
