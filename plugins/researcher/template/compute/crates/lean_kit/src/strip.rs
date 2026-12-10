//! Removing comments from Lean 4 source.
//!
//! Lean 4 has line comments (`--` to the end of the line) and block comments (`/-` ... `-/`), and block comments
//! nest. Docstrings (`/--` ... `-/`) and module docstrings (`/-!` ... `-/`) are block comments for this purpose: they
//! are where a statement's plain-words paraphrase lives, which is what a blind reader must not see. Comment markers
//! inside a string literal (`"..."`, with backslash escapes) are text, not comments.
//!
//! Not handled: raw string literals (`r"..."`, `r#"..."#`). A raw string holding `--` or `/-` would be cut. Lean
//! statements and definitions rarely contain one; `strip_comments` is checked against the file it is given by
//! compiling its output.

/// The source with every comment removed, trailing spaces trimmed, and runs of blank lines shortened to one.
pub fn strip_comments(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let mut depth = 0usize; // nesting depth of block comments
    let mut in_string = false;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if depth > 0 {
            if c == '/' && next == Some('-') {
                depth += 1;
                i += 2;
            } else if c == '-' && next == Some('/') {
                depth -= 1;
                i += 2;
            } else {
                // A newline inside a comment is kept, so the code's line structure survives.
                if c == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }
        if in_string {
            out.push(c);
            if c == '\\' {
                if let Some(n) = next {
                    out.push(n);
                    i += 2;
                    continue;
                }
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        match (c, next) {
            ('"', _) => {
                in_string = true;
                out.push(c);
                i += 1;
            }
            ('/', Some('-')) => {
                depth = 1;
                i += 2;
            }
            ('-', Some('-')) => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    tidy(&out)
}

/// Trailing spaces trimmed, blank-line runs shortened to one, no blank lines at either end.
fn tidy(src: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in src.lines().map(str::trim_end) {
        if line.is_empty() && lines.last().is_none_or(|l| l.is_empty()) {
            continue;
        }
        lines.push(line);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let mut s = lines.join("\n");
    s.push('\n');
    s
}
