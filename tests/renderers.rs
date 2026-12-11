use learn_rust::{highlight, markdown};
use ratatui::style::Modifier;

fn line_texts<'a>(lines: impl Iterator<Item = ratatui::text::Line<'a>>) -> Vec<String> {
    lines
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect()
}

#[test]
fn markdown_renders_blocks_and_inline() {
    let md = "\
# Title here

A paragraph with **bold**, *italic* and `code` in it.

- first bullet
- second bullet

1. numbered one
2. numbered two

```rust
let x = 1;
```
";
    let text = markdown::render(md);
    let joined: String = text
        .lines
        .iter()
        .map(|l| {
            l.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");

    assert!(joined.contains("Title here"), "{joined}");
    assert!(joined.contains("bold"), "{joined}");
    assert!(joined.contains("code"), "{joined}");
    assert!(joined.contains("•"), "{joined}");
    assert!(joined.contains("1. numbered one"), "{joined}");
    assert!(joined.contains("let x = 1;"), "{joined}");

    // The heading is bold; the inline code span is not plain-paragraph text.
    let heading = &text.lines[0];
    assert!(
        heading
            .spans
            .iter()
            .any(|s| s.style.add_modifier.contains(Modifier::BOLD)),
        "heading should be bold: {heading:?}"
    );
    let paragraph = &text.lines[1];
    assert!(
        paragraph
            .spans
            .iter()
            .any(|s| s.style.add_modifier.contains(Modifier::BOLD)),
        "bold span missing: {paragraph:?}"
    );
    assert!(
        paragraph.spans.iter().any(|s| s.content.as_ref() == "code"
            && s.style.fg == Some(ratatui::style::Color::Rgb(0xa5, 0xd6, 0xff))),
        "inline code span missing: {paragraph:?}"
    );
}

#[test]
fn problem_statement_drops_leading_h1_matching_title() {
    let text = markdown::render_problem_statement(
        "# Make it mutable\n\nRust variables are immutable.\n",
        "Make it mutable",
    );
    let joined = line_texts(text.lines.iter().cloned()).join("\n");
    assert!(!joined.contains("Make it mutable"), "{joined}");
    assert!(joined.contains("Rust variables are immutable"), "{joined}");

    // Trimmed and case-insensitive.
    let text = markdown::render_problem_statement(
        "\n#  make IT mutable  \n\nBody text.\n",
        "  Make it mutable ",
    );
    let joined = line_texts(text.lines.iter().cloned()).join("\n");
    assert!(!joined.to_lowercase().contains("make it mutable"), "{joined}");
    assert!(joined.contains("Body text"), "{joined}");

    // A leading H1 that does not match the title is kept.
    let text = markdown::render_problem_statement(
        "# Something else\n\nBody text.\n",
        "Make it mutable",
    );
    let joined = line_texts(text.lines.iter().cloned()).join("\n");
    assert!(joined.contains("Something else"), "{joined}");

    // Only H1 is dropped: a matching H2 is kept.
    let text = markdown::render_problem_statement(
        "## Make it mutable\n\nBody text.\n",
        "Make it mutable",
    );
    let joined = line_texts(text.lines.iter().cloned()).join("\n");
    assert!(joined.contains("Make it mutable"), "{joined}");
}

#[test]
fn markdown_empty_input_is_empty() {
    let text = markdown::render("");
    assert!(text.lines.is_empty());
}

#[test]
fn highlight_is_lossless_and_colours_keywords() {
    let src = "pub fn add(a: i32) -> i32 {\n    // sum them\n    a + 41 + 1\n}\n";
    let lines = highlight::code(src);
    let texts = line_texts(lines.iter().cloned());
    // Lossless per line (a trailing newline produces no extra content).
    assert_eq!(texts[0], "pub fn add(a: i32) -> i32 {");
    assert_eq!(texts[1], "    // sum them");
    assert_eq!(texts[2], "    a + 41 + 1");
    assert_eq!(texts[3], "}");

    let all: Vec<String> = lines
        .iter()
        .flat_map(|l| l.spans.iter().map(|s| s.content.to_string()))
        .collect();
    assert!(all.iter().any(|s| s == "fn"), "keyword span: {all:?}");
    assert!(all.iter().any(|s| s == "41"), "number span: {all:?}");

    // `fn` gets the keyword style (#ff7b72).
    let has_keyword_style = lines.iter().flat_map(|l| l.spans.iter()).any(|s| {
        s.content.as_ref() == "fn"
            && s.style.fg == Some(ratatui::style::Color::Rgb(0xff, 0x7b, 0x72))
    });
    assert!(has_keyword_style);
}

#[test]
fn highlight_handles_strings_macros_and_attributes() {
    let src = "#[derive(Debug)]\nfn main() { println!(\"hi\\n\"); let c = 'x'; }\n";
    let lines = highlight::code(src);
    let joined = line_texts(lines.iter().cloned()).join("\n");
    assert_eq!(joined.trim(), src.trim());

    let spans: Vec<_> = lines.iter().flat_map(|l| l.spans.iter()).collect();
    assert!(
        spans.iter().any(|s| s.content.as_ref().contains("derive")),
        "attribute span: {:?}",
        spans.iter().map(|s| s.content.as_ref()).collect::<Vec<_>>()
    );
    assert!(
        spans
            .iter()
            .any(|s| s.content.as_ref() == "println!".trim_end_matches('!')
                || s.content.as_ref().contains("println")),
        "macro span"
    );
    assert!(
        spans
            .iter()
            .any(|s| s.content.as_ref().contains("\"hi\\n\"")),
        "string span: {:?}",
        spans.iter().map(|s| s.content.as_ref()).collect::<Vec<_>>()
    );
}
