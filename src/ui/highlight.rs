//! Zero-regex, single-pass lexical syntax & Markdown highlighter for the presentation layer.

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

use crate::{agents::EventFormat, content::CodeLang, theme::ThemePalette};

/// Highlights a single line of source code with optional line number gutter and diff background tinting.
pub fn highlight_code_line(
    raw: &str,
    lang: CodeLang,
    line_no: Option<u32>,
    rail_prefix: (&'static str, Color),
    theme: &ThemePalette,
) -> Line<'static> {
    highlight_patch(raw, lang, line_no, rail_prefix, None, usize::MAX, theme)
}

pub(super) fn highlight_patch(
    raw: &str,
    lang: CodeLang,
    line_no: Option<u32>,
    rail_prefix: (&'static str, Color),
    format: Option<EventFormat>,
    width: usize,
    theme: &ThemePalette,
) -> Line<'static> {
    if lang == CodeLang::Markdown {
        return highlight_markdown_line(raw, rail_prefix, theme);
    }

    let mut spans: Vec<Span<'static>> = Vec::with_capacity(14);
    if !rail_prefix.0.is_empty() {
        spans.push(Span::styled(
            rail_prefix.0,
            Style::default().fg(rail_prefix.1),
        ));
    }

    // Check unified diff markers (`+`, `-`, `@@`)
    let (diff_bg, diff_sign, code_body) =
        if let Some(rest) = raw.strip_prefix("+ ").or_else(|| raw.strip_prefix("+\t")) {
            (
                Some(theme.diff_add_bg),
                Some(('+', theme.diff_add_fg)),
                rest,
            )
        } else if raw == "+" {
            (Some(theme.diff_add_bg), Some(('+', theme.diff_add_fg)), "")
        } else if let Some(rest) = raw.strip_prefix("- ").or_else(|| raw.strip_prefix("-\t")) {
            (
                Some(theme.diff_del_bg),
                Some(('-', theme.diff_del_fg)),
                rest,
            )
        } else if raw == "-" {
            (Some(theme.diff_del_bg), Some(('-', theme.diff_del_fg)), "")
        } else if raw.starts_with("@@") {
            let mut s = spans;
            s.push(Span::styled(
                format!("  {raw}"),
                Style::default()
                    .fg(theme.accent_secondary)
                    .add_modifier(Modifier::DIM),
            ));
            return Line::from(s);
        } else {
            (None, None, raw)
        };

    let apply_bg = |st: Style| match diff_bg {
        Some(bg) => st.bg(bg),
        None => st,
    };

    let number_style = apply_bg(Style::default().fg(theme.fg_muted));
    if width >= 23
        && format != Some(EventFormat::Brief)
        && let Some(n) = line_no
    {
        spans.push(Span::styled(format!("{n:>3} "), number_style));
    }
    if let Some((ch, color)) = diff_sign {
        spans.push(Span::styled(
            format!("{ch} "),
            apply_bg(Style::default().fg(color).add_modifier(Modifier::BOLD)),
        ));
    } else {
        spans.push(Span::styled("  ", number_style));
    }

    // On a split, reserve space for the actual identifier instead of showing
    // a whole row of indentation followed by an ellipsis.
    let trimmed = code_body.trim_start_matches(' ');
    let indent = (code_body.len() - trimmed.len()).min(width.saturating_sub(20) / 3);
    let body = &code_body[code_body.len() - trimmed.len() - indent..];
    tokenize_into_spans(body, lang, diff_bg, theme, &mut spans);

    let line = Line::from(spans);
    if let Some(bg) = diff_bg {
        line.style(Style::default().bg(bg))
    } else {
        line
    }
}

/// Highlights Markdown engineering docs (RFCs, ADRs, ASCII diagrams, benchmark tables, checklists).
pub fn highlight_markdown_line(
    raw: &str,
    rail_prefix: (&'static str, Color),
    theme: &ThemePalette,
) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::with_capacity(8);
    if !rail_prefix.0.is_empty() {
        spans.push(Span::styled(
            rail_prefix.0,
            Style::default().fg(rail_prefix.1),
        ));
    } else {
        spans.push(Span::raw("  "));
    }

    let trimmed = raw.trim_start();
    if trimmed.starts_with("# ") || trimmed.starts_with("## ") || trimmed.starts_with("### ") {
        spans.push(Span::styled(
            raw.to_string(),
            Style::default()
                .fg(theme.accent_primary)
                .add_modifier(Modifier::BOLD),
        ));
    } else if trimmed.starts_with('|') {
        let mut cur = String::new();
        for ch in raw.chars() {
            if ch == '|' {
                if !cur.is_empty() {
                    spans.push(Span::styled(
                        std::mem::take(&mut cur),
                        Style::default().fg(theme.fg),
                    ));
                }
                spans.push(Span::styled("|", Style::default().fg(theme.border_focus)));
            } else {
                cur.push(ch);
            }
        }
        if !cur.is_empty() {
            spans.push(Span::styled(cur, Style::default().fg(theme.fg)));
        }
    } else if trimmed.starts_with("> ") {
        spans.push(Span::styled(
            "▎ ",
            Style::default().fg(theme.accent_secondary),
        ));
        spans.push(Span::styled(
            trimmed.trim_start_matches("> ").to_string(),
            Style::default()
                .fg(theme.fg_muted)
                .add_modifier(Modifier::ITALIC),
        ));
    } else if trimmed.starts_with("- [x] ") || trimmed.starts_with("* [x] ") {
        spans.push(Span::styled("  ✓ ", Style::default().fg(theme.ok)));
        spans.push(Span::styled(
            trimmed[6..].to_string(),
            Style::default().fg(theme.fg),
        ));
    } else if trimmed.starts_with("- [ ] ") || trimmed.starts_with("* [ ] ") {
        spans.push(Span::styled("  ○ ", Style::default().fg(theme.warn)));
        spans.push(Span::styled(
            trimmed[6..].to_string(),
            Style::default().fg(theme.fg_muted),
        ));
    } else if trimmed.contains("──")
        || trimmed.contains('┌')
        || trimmed.contains('└')
        || trimmed.contains('│')
    {
        spans.push(Span::styled(
            raw.to_string(),
            Style::default().fg(theme.syn_type),
        ));
    } else {
        let mut in_code = false;
        for segment in raw.split('`') {
            if !segment.is_empty() {
                if in_code {
                    spans.push(Span::styled(
                        format!("`{segment}`"),
                        Style::default().fg(theme.syn_macro).bg(theme.composer_bg),
                    ));
                } else {
                    spans.push(Span::styled(
                        segment.to_string(),
                        Style::default().fg(theme.fg),
                    ));
                }
            }
            in_code = !in_code;
        }
    }

    Line::from(spans)
}

fn tokenize_into_spans(
    line: &str,
    lang: CodeLang,
    bg: Option<Color>,
    theme: &ThemePalette,
    out: &mut Vec<Span<'static>>,
) {
    let style_with = |fg: Color, bold: bool, italic: bool| {
        let mut s = Style::default().fg(fg);
        if let Some(b) = bg {
            s = s.bg(b);
        }
        if bold {
            s = s.add_modifier(Modifier::BOLD);
        }
        if italic {
            s = s.add_modifier(Modifier::ITALIC);
        }
        s
    };

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        let b = bytes[i];

        if (b == b'/' && i + 1 < len && bytes[i + 1] == b'/')
            || (b == b'#' && matches!(lang, CodeLang::Python | CodeLang::Shell))
            || (b == b'-' && i + 1 < len && bytes[i + 1] == b'-' && lang == CodeLang::Sql)
        {
            out.push(Span::styled(
                line[i..].to_string(),
                style_with(theme.syn_comment, false, true),
            ));
            break;
        }

        if (b == b'#' && i + 1 < len && bytes[i + 1] == b'[')
            || (b == b'@' && !matches!(lang, CodeLang::Sql))
        {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || matches!(bytes[i], b'_' | b'[' | b']' | b'(' | b')' | b':'))
            {
                i += 1;
            }
            out.push(Span::styled(
                line[start..i].to_string(),
                style_with(theme.syn_macro, false, false),
            ));
            continue;
        }

        if b == b'"' || (b == b'\'' && lang != CodeLang::Rust) {
            let quote = b;
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(len);
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(Span::styled(
                line[start..i].to_string(),
                style_with(theme.syn_string, false, false),
            ));
            continue;
        }

        if b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            out.push(Span::styled(
                line[start..i].to_string(),
                style_with(theme.syn_number, false, false),
            ));
            continue;
        }

        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &line[start..i];

            if i < len && bytes[i] == b'!' {
                i += 1;
                out.push(Span::styled(
                    line[start..i].to_string(),
                    style_with(theme.syn_macro, false, false),
                ));
            } else if is_keyword(ident, lang) {
                out.push(Span::styled(
                    ident.to_string(),
                    style_with(theme.syn_keyword, true, false),
                ));
            } else if is_builtin_type(ident)
                || ident.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            {
                out.push(Span::styled(
                    ident.to_string(),
                    style_with(theme.syn_type, false, false),
                ));
            } else if i < len
                && (bytes[i] == b'(' || (bytes[i] == b':' && i + 1 < len && bytes[i + 1] == b'<'))
            {
                out.push(Span::styled(
                    ident.to_string(),
                    style_with(theme.syn_fn, false, false),
                ));
            } else {
                out.push(Span::styled(
                    ident.to_string(),
                    style_with(theme.fg, false, false),
                ));
            }
            continue;
        }

        if b.is_ascii_whitespace() {
            let start = i;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            out.push(Span::styled(
                line[start..i].to_string(),
                style_with(theme.fg, false, false),
            ));
            continue;
        }

        let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
        let tok = &line[i..i + ch_len];
        let color = if matches!(
            b,
            b'=' | b'-' | b'+' | b'*' | b'&' | b'|' | b'<' | b'>' | b'?' | b':'
        ) {
            theme.syn_operator
        } else {
            theme.fg_muted
        };
        out.push(Span::styled(
            tok.to_string(),
            style_with(color, false, false),
        ));
        i += ch_len;
    }
}

fn is_keyword(ident: &str, lang: CodeLang) -> bool {
    if lang == CodeLang::Sql {
        return matches!(
            ident.to_ascii_uppercase().as_str(),
            "SELECT"
                | "FROM"
                | "WHERE"
                | "WITH"
                | "AS"
                | "JOIN"
                | "LEFT"
                | "INNER"
                | "ON"
                | "GROUP"
                | "BY"
                | "ORDER"
                | "LIMIT"
                | "CREATE"
                | "INDEX"
                | "CONCURRENTLY"
                | "USING"
                | "INSERT"
                | "INTO"
                | "VALUES"
                | "UPDATE"
                | "SET"
                | "RETURNING"
                | "AND"
                | "OR"
                | "NOT"
                | "NULL"
                | "PARTITION"
                | "DESC"
        );
    }

    matches!(
        ident,
        "fn" | "pub"
            | "let"
            | "mut"
            | "const"
            | "static"
            | "async"
            | "await"
            | "impl"
            | "trait"
            | "struct"
            | "enum"
            | "match"
            | "if"
            | "else"
            | "for"
            | "while"
            | "loop"
            | "return"
            | "use"
            | "mod"
            | "crate"
            | "self"
            | "where"
            | "move"
            | "unsafe"
            | "type"
            | "func"
            | "package"
            | "import"
            | "defer"
            | "go"
            | "chan"
            | "select"
            | "case"
            | "switch"
            | "interface"
            | "var"
            | "export"
            | "default"
            | "function"
            | "class"
            | "extends"
            | "implements"
            | "readonly"
            | "new"
            | "try"
            | "catch"
            | "throw"
            | "def"
            | "from"
            | "with"
            | "yield"
            | "lambda"
            | "None"
            | "True"
            | "False"
            | "true"
            | "false"
            | "null"
            | "nil"
            | "comptime"
            | "errdefer"
            | "orelse"
            | "actor"
            | "guard"
            | "suspend"
            | "val"
            | "fun"
            | "when"
            | "constexpr"
            | "template"
            | "typename"
            | "auto"
            | "co_await"
            | "message"
            | "service"
            | "rpc"
            | "returns"
            | "repeated"
    )
}

fn is_builtin_type(ident: &str) -> bool {
    matches!(
        ident,
        "u8" | "u16"
            | "u32"
            | "u64"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "isize"
            | "f32"
            | "f64"
            | "bool"
            | "str"
            | "int"
            | "int64"
            | "uint64"
            | "uint32"
            | "float32"
            | "float64"
            | "string"
            | "number"
            | "boolean"
            | "void"
            | "any"
            | "unknown"
            | "never"
            | "error"
            | "byte"
            | "vec2f"
            | "vec3f"
            | "vec4f"
            | "mat4x4f"
    )
}
