//! Wrapping primitives for fixed-width text.

/// Options that control how a document is reflowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WrapOptions {
    /// Column limit for wrapped lines.
    pub width: usize,
    /// Carry leading indentation into every wrapped line.
    pub keep_indent: bool,
}

impl Default for WrapOptions {
    fn default() -> Self {
        Self {
            width: 72,
            keep_indent: true,
        }
    }
}

/// A document split into wrapped lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wrapped {
    /// Wrapped lines, in document order.
    pub lines: Vec<String>,
}

impl Wrapped {
    /// Render the lines back into text with one trailing newline.
    pub fn render(&self) -> String {
        let mut out = self.lines.join("\n");
        out.push('\n');
        out
    }
}

/// Split a line into its leading whitespace and the remaining body.
pub fn split_indent(line: &str) -> (&str, &str) {
    let mut cut = line.len();
    for (idx, ch) in line.char_indices() {
        if !ch.is_whitespace() {
            cut = idx;
            break;
        }
    }
    line.split_at(cut)
}

/// Wrap one logical line, keeping indentation when the options ask for it.
pub fn wrap_line(line: &str, opts: WrapOptions) -> Vec<String> {
    let (indent, body) = if opts.keep_indent {
        split_indent(line)
    } else {
        ("", line.trim())
    };
    let indent_width = indent.chars().count();
    let available = opts.width.saturating_sub(indent_width).max(1);

    let mut out = Vec::new();
    let mut current = String::new();
    let mut current_len = 0usize;

    for word in body.split_whitespace() {
        let word_len = word.chars().count();
        if current_len == 0 {
            current.push_str(word);
            current_len = word_len;
        } else if current_len + 1 + word_len <= available {
            current.push(' ');
            current.push_str(word);
            current_len += 1 + word_len;
        } else {
            out.push(format!("{indent}{current}"));
            current.clear();
            current.push_str(word);
            current_len = word_len;
        }
    }

    if current_len > 0 {
        out.push(format!("{indent}{current}"));
    }
    if out.is_empty() {
        out.push(indent.to_string());
    }
    out
}

/// Wrap every line of a document, dropping a final newline if present.
pub fn wrap_text(text: &str, opts: WrapOptions) -> Wrapped {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let mut lines = Vec::new();
    for raw in body.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        lines.extend(wrap_line(line, opts));
    }
    Wrapped { lines }
}

/// Longest line width in columns.
pub fn longest_line(lines: &[String]) -> usize {
    lines.iter().map(|line| line.chars().count()).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(width: usize) -> WrapOptions {
        WrapOptions {
            width,
            keep_indent: true,
        }
    }

    #[test]
    fn wraps_on_word_boundaries() {
        let lines = wrap_line("the nightly cron job rotates logs", opts(12));
        assert_eq!(lines, vec!["the nightly", "cron job", "rotates logs"]);
    }

    #[test]
    fn keeps_indentation_on_every_line() {
        let lines = wrap_line("    alpha beta gamma", opts(12));
        assert_eq!(lines, vec!["    alpha", "    beta", "    gamma"]);
    }

    #[test]
    fn long_word_gets_its_own_line() {
        let lines = wrap_line("supercalifragilistic end", opts(10));
        assert_eq!(lines, vec!["supercalifragilistic", "end"]);
    }

    #[test]
    fn blank_lines_are_preserved() {
        let out = wrap_text("alpha\n\nbeta\n", opts(72));
        assert_eq!(out.render(), "alpha\n\nbeta\n");
    }

    #[test]
    fn longest_line_counts_columns() {
        let lines = vec![String::from("abc"), String::from("de")];
        assert_eq!(longest_line(&lines), 3);
    }
}
