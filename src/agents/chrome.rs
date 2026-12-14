//! Terminal chrome is rebuilt from a small, read-only session snapshot. The same
//! renderers serve a full terminal, a split and the one-line swarm view.

mod header;
mod status;
pub(crate) mod tools;

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

use super::{BuiltinPersona, PersonaSpec};
use crate::{theme::ThemePalette, util::display_width};

/// Describe a dependency without exposing the mutable simulation to the renderer.
#[derive(Debug, Clone, Copy)]
pub enum Transfer<'a> {
    Queued {
        owner: &'a str,
        file: &'a str,
        progress: u8,
    },
    Incoming {
        owner: &'a str,
        file: &'a str,
    },
    Running {
        waiting: usize,
    },
    Sent {
        recipients: usize,
    },
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RecentEvents<'a> {
    pub reads: usize,
    pub edits: usize,
    pub commands: usize,
    pub added: u32,
    pub removed: u32,
    pub latest_command: Option<&'a str>,
    pub latest_result: Option<bool>,
    /// A fixed-size plot of the last 16 events, oldest first.
    pub levels: [u8; 16],
}

#[derive(Debug, Clone, Copy)]
pub struct AgentChromeTelemetry<'a> {
    pub repo_name: &'a str,
    pub branch: &'a str,
    pub active_file: &'a str,
    pub role_tag: &'a str,
    pub phase_label: &'static str,
    pub gate: &'static str,
    pub transfer: Transfer<'a>,
    pub recent: RecentEvents<'a>,
    pub progress: u8,
    pub elapsed_secs: u32,
    pub session_code: &'a str,
}

type Row = Line<'static>;
type Cell = Span<'static>;

struct Ink {
    accent: Style,
    secondary: Style,
    bold: Style,
    text: Style,
    muted: Style,
    rule: Style,
    ok: Style,
    err: Style,
    surface: Color,
    tag: Style,
}

impl Ink {
    fn new(spec: &PersonaSpec, t: &ThemePalette) -> Self {
        let accent = t.adapt_accent(spec.accent);
        Self {
            accent: fg(accent).add_modifier(Modifier::BOLD),
            secondary: fg(t.adapt_accent(spec.secondary)),
            bold: fg(t.fg_bright).add_modifier(Modifier::BOLD),
            text: fg(t.fg),
            muted: fg(t.fg_muted),
            rule: fg(t.fg_dim),
            ok: fg(t.ok),
            err: fg(t.err),
            surface: t.composer_bg,
            tag: fg(t.pill_fg_on(accent))
                .bg(accent)
                .add_modifier(Modifier::BOLD),
        }
    }
}

fn fg(color: Color) -> Style {
    Style::default().fg(color)
}

fn paint(s: impl Into<std::borrow::Cow<'static, str>>, style: Style) -> Cell {
    Span::styled(s, style)
}

/// Crop at a grapheme boundary. Preserve span styling and leave space for the
/// ellipsis even if the cut falls exactly between two spans.
pub(crate) fn fit(mut row: Row, width: usize) -> Row {
    if row.width() <= width {
        return row;
    }
    let mut left = width.saturating_sub(1);
    let mut keep = 0;
    for span in &mut row.spans {
        let len = span.width();
        if len > left {
            let mut clipped = String::new();
            for g in span.styled_graphemes(Style::default()) {
                let w = display_width(g.symbol);
                if w > left {
                    break;
                }
                left -= w;
                clipped.push_str(g.symbol);
            }
            if !clipped.is_empty() {
                span.content = clipped.into();
                keep += 1;
            }
            break;
        }
        keep += 1;
        left -= len;
    }
    row.spans.truncate(keep);
    if width > 0 {
        let style = row.spans.last().map(|s| s.style).unwrap_or_default();
        row.push_span(paint("…", style));
    }
    row
}

/// Preserve the right-hand field as a unit, or drop it when the two collide.
fn pair(mut left: Row, right: Row, width: usize) -> Row {
    let used = left.width() + right.width();
    if !right.spans.is_empty() && used < width {
        left.push_span(" ".repeat(width - used));
        left.spans.extend(right.spans);
    }
    fit(left, width)
}
