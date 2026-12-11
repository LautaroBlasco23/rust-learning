//! A small Rust syntax highlighter producing `ratatui` lines — no
//! external highlighting crate.
//!
//! Recognises keywords, type names (capitalised identifiers), function
//! names, macro invocations, attributes, strings, char literals,
//! numbers, lifetimes and comments. It is a lexer, not a parser: good
//! enough for learner-sized snippets, and always lossless (concatenating
//! the spans of every line reproduces the input).

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Keyword,
    TypeName,
    FunctionName,
    MacroName,
    Attribute,
    StringLit,
    Number,
    Comment,
    Lifetime,
    Plain,
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

fn style_for(kind: Kind) -> Style {
    match kind {
        Kind::Keyword => Style::default().fg(rgb(0xff, 0x7b, 0x72)),
        Kind::TypeName => Style::default().fg(rgb(0x79, 0xc0, 0xff)),
        Kind::FunctionName => Style::default().fg(rgb(0xd2, 0xa8, 0xff)),
        Kind::MacroName => Style::default().fg(rgb(0xff, 0xa6, 0x57)),
        Kind::Attribute => Style::default().fg(rgb(0xff, 0xa6, 0x57)),
        Kind::StringLit => Style::default().fg(rgb(0xa5, 0xd6, 0xff)),
        Kind::Number => Style::default().fg(rgb(0x79, 0xc0, 0xff)),
        Kind::Comment => Style::default()
            .fg(rgb(0x8b, 0x94, 0x9e))
            .add_modifier(Modifier::ITALIC),
        Kind::Lifetime => Style::default().fg(rgb(0x79, 0xc0, 0xff)),
        Kind::Plain => Style::default().fg(rgb(0xe6, 0xed, 0xf3)),
    }
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

/// Highlight Rust source into styled lines.
pub fn code(src: &str) -> Vec<Line<'static>> {
    let chars: Vec<char> = src.chars().collect();
    let mut tokens: Vec<(String, Kind)> = Vec::new();
    let mut i = 0;

    let take_while = |chars: &[char], start: usize, f: &dyn Fn(char) -> bool| -> usize {
        let mut j = start;
        while j < chars.len() && f(chars[j]) {
            j += 1;
        }
        j
    };

    while i < chars.len() {
        let c = chars[i];

        // Comments: // line, /* block (nesting) */
        if c == '/' && next(&chars, i) == Some('/') {
            let j = take_while(&chars, i, &|ch| ch != '\n');
            push(&mut tokens, &chars[i..j], Kind::Comment);
            i = j;
            continue;
        }
        if c == '/' && next(&chars, i) == Some('*') {
            let mut depth = 0;
            let mut j = i;
            while j < chars.len() {
                if chars[j] == '/' && next(&chars, j) == Some('*') {
                    depth += 1;
                    j += 2;
                } else if chars[j] == '*' && next(&chars, j) == Some('/') {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            push(&mut tokens, &chars[i..j.min(chars.len())], Kind::Comment);
            i = j;
            continue;
        }

        // Attributes: #[...] (whole bracket pair, string-aware enough).
        if c == '#' && next(&chars, i) == Some('[') {
            let mut j = i + 2;
            let mut depth = 1;
            while j < chars.len() && depth > 0 {
                match chars[j] {
                    '[' => depth += 1,
                    ']' => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            push(&mut tokens, &chars[i..j], Kind::Attribute);
            i = j;
            continue;
        }

        // Raw strings: r"..." r#"..."# and byte variants br"..."#
        if let Some(len) = raw_string_len(&chars, i) {
            push(&mut tokens, &chars[i..len], Kind::StringLit);
            i = len;
            continue;
        }

        // Byte string / plain string / suffix-prefixed handled below via b".
        if (c == 'b' && next(&chars, i) == Some('"')) || (c == 'b' && next(&chars, i) == Some('\''))
        {
            let (len, kind) = quoted_len(&chars, i + 1);
            push(&mut tokens, &chars[i..len], kind);
            i = len;
            continue;
        }
        if c == '"' {
            let (len, _) = quoted_len(&chars, i);
            push(&mut tokens, &chars[i..len], Kind::StringLit);
            i = len;
            continue;
        }

        // Char literal vs lifetime.
        if c == '\'' {
            if let Some(len) = char_literal_len(&chars, i) {
                push(&mut tokens, &chars[i..len], Kind::StringLit);
                i = len;
            } else {
                let j = take_while(&chars, i + 1, &|ch| ch.is_alphanumeric() || ch == '_');
                if j > i + 1 {
                    push(&mut tokens, &chars[i..j], Kind::Lifetime);
                    i = j;
                } else {
                    push(&mut tokens, &chars[i..i + 1], Kind::Plain);
                    i += 1;
                }
            }
            continue;
        }

        // Numbers: 123, 1_000, 3.14, 0xFF, 1e10, 42usize ...
        if c.is_ascii_digit() {
            let j = number_len(&chars, i);
            push(&mut tokens, &chars[i..j], Kind::Number);
            i = j;
            continue;
        }

        // Identifiers and keywords.
        if c.is_alphabetic() || c == '_' {
            let j = take_while(&chars, i, &|ch| ch.is_alphanumeric() || ch == '_');
            let word: String = chars[i..j].iter().collect();
            let following = chars.get(j).copied();
            let kind = if KEYWORDS.contains(&word.as_str()) {
                Kind::Keyword
            } else if following == Some('!') {
                Kind::MacroName
            } else if word.chars().next().is_some_and(|f| f.is_uppercase()) {
                Kind::TypeName
            } else if following == Some('(') {
                Kind::FunctionName
            } else {
                Kind::Plain
            };
            push(&mut tokens, &chars[i..j], kind);
            i = j;
            continue;
        }

        // Anything else (whitespace, punctuation): one char at a time,
        // merged later by adjacent-same-style coalescing in push().
        push(&mut tokens, &chars[i..i + 1], Kind::Plain);
        i += 1;
    }

    assemble(tokens)
}

fn next(chars: &[char], i: usize) -> Option<char> {
    chars.get(i + 1).copied()
}

fn push(tokens: &mut Vec<(String, Kind)>, slice: &[char], kind: Kind) {
    if slice.is_empty() {
        return;
    }
    let text: String = slice.iter().collect();
    if let Some(last) = tokens.last_mut() {
        if last.1 == kind {
            last.0.push_str(&text);
            return;
        }
    }
    tokens.push((text, kind));
}

/// If a raw string starts at `i`, return the index just past its end.
fn raw_string_len(chars: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    if chars.get(j) == Some(&'b') {
        j += 1;
    }
    if chars.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let mut hashes = 0;
    while chars.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    if chars.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < chars.len() {
        if chars[j] == '"' {
            let mut k = j + 1;
            let mut seen = 0;
            while seen < hashes && chars.get(k) == Some(&'#') {
                seen += 1;
                k += 1;
            }
            if seen == hashes {
                return Some(k);
            }
        }
        j += 1;
    }
    Some(chars.len())
}

/// Length of a quoted string or char literal starting at `i`
/// (`chars[i]` is `"` or `'`); returns end index past the closing quote.
fn quoted_len(chars: &[char], i: usize) -> (usize, Kind) {
    let quote = chars[i];
    let mut j = i + 1;
    while j < chars.len() {
        match chars[j] {
            '\\' => j += 2,
            c if c == quote => return (j + 1, Kind::StringLit),
            '\n' if quote == '"' => return (j, Kind::StringLit),
            _ => j += 1,
        }
    }
    (chars.len(), Kind::StringLit)
}

/// `'x'`, `'\n'`, `'\u{1F600}'` — but not lifetimes like `'a`.
fn char_literal_len(chars: &[char], i: usize) -> Option<usize> {
    let mut j = i + 1;
    if chars.get(j) == Some(&'\\') {
        j += 1;
        if chars.get(j) == Some(&'u') {
            // \u{...}
            j += 1;
            if chars.get(j) != Some(&'{') {
                return None;
            }
            while j < chars.len() && chars[j] != '}' {
                j += 1;
            }
            j += 1;
        } else {
            j += 1; // single escaped char (n, t, \\, \', xNN handled loosely)
            if chars.get(j - 1) == Some(&'x') {
                while j < chars.len() && chars[j].is_ascii_hexdigit() {
                    j += 1;
                }
            }
        }
    } else {
        j += 1;
    }
    if chars.get(j) == Some(&'\'') {
        Some(j + 1)
    } else {
        None
    }
}

fn number_len(chars: &[char], i: usize) -> usize {
    let mut j = i;
    // Radix / float / exponent / suffix all consumed greedily, but stop
    // before a range `..` or a method-call `.` on an integer literal.
    if chars[j] == '0' && matches!(chars.get(j + 1), Some('x' | 'o' | 'b')) {
        j += 2;
        while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
            j += 1;
        }
        return j;
    }
    while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '_') {
        j += 1;
    }
    if chars.get(j) == Some(&'.') && chars.get(j + 1).is_some_and(|c| c.is_ascii_digit()) {
        j += 1;
        while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '_') {
            j += 1;
        }
    }
    if matches!(chars.get(j), Some('e' | 'E')) {
        let mut k = j + 1;
        if matches!(chars.get(k), Some('+' | '-')) {
            k += 1;
        }
        if chars.get(k).is_some_and(|c| c.is_ascii_digit()) {
            j = k;
            while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '_') {
                j += 1;
            }
        }
    }
    // Type suffix (usize, f64, ...). Only consume when it starts the
    // suffix immediately; identifiers after whitespace are untouched.
    while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
        j += 1;
    }
    j
}

/// Split tokens on newlines into styled lines (coalescing same-style
/// neighbours was already done in `push`).
fn assemble(tokens: Vec<(String, Kind)>) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut current: Vec<Span<'static>> = Vec::new();
    for (text, kind) in tokens {
        let style = style_for(kind);
        let mut rest: &str = &text;
        while let Some(pos) = rest.find('\n') {
            let (before, after) = rest.split_at(pos);
            if !before.is_empty() {
                current.push(Span::styled(before.to_string(), style));
            }
            lines.push(Line::from(std::mem::take(&mut current)));
            rest = &after[1..];
        }
        if !rest.is_empty() {
            current.push(Span::styled(rest.to_string(), style));
        }
    }
    lines.push(Line::from(current));
    lines
}
