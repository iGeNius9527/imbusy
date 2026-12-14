//! The same event can be shown as a column, a numbered entry, an inline
//! annotation, or a two-line evidence record. No entries execute anything.
use super::{Ink, PersonaSpec, Row, fit, paint, pair};
use crate::{
    agents::{EventFormat, ToolKind},
    theme::ThemePalette,
    util::{display_width, short_filename},
};

pub(crate) struct ToolCall<'a> {
    pub kind: ToolKind,
    pub target: &'a str,
    pub added: u32,
    pub removed: u32,
    pub ordinal: usize,
    pub outcome: Option<bool>,
}

impl PersonaSpec {
    pub fn format_tool_call(
        &self,
        kind: ToolKind,
        target: &str,
        added: u32,
        removed: u32,
        theme: &ThemePalette,
    ) -> Row {
        let call = ToolCall {
            kind,
            target,
            added,
            removed,
            ordinal: 1,
            outcome: None,
        };
        // Compact output for callers without a viewport.
        self.tool_rows(&call, target.len() + 64, false, theme)
            .remove(0)
    }

    pub(crate) fn tool_rows(
        &self,
        event: &ToolCall<'_>,
        width: usize,
        details: bool,
        theme: &ThemePalette,
    ) -> Vec<Row> {
        let ink = Ink::new(self, theme);
        let (tag, title) = match event.kind {
            ToolKind::Read => ("READ", "Source excerpt"),
            ToolKind::Search => ("FIND", "Matches"),
            ToolKind::Edit => ("EDIT", "Revision"),
            ToolKind::Write => ("SAVE", "New file"),
            ToolKind::Bash => ("RUN", "Command"),
        };
        let (path, range) = if event.kind == ToolKind::Read {
            file_range(event.target)
        } else {
            (event.target, None)
        };
        let subject = if matches!(
            event.kind,
            ToolKind::Edit | ToolKind::Write | ToolKind::Read
        ) && display_width(path) + 10 > width
        {
            short_filename(path)
        } else {
            path
        };
        let tail = if let Some(success) = event.outcome {
            if success {
                paint("pass", ink.ok).into()
            } else {
                paint("failed", ink.err).into()
            }
        } else if let Some((a, b)) = range {
            paint(format!("L{a}–{b}"), ink.muted).into()
        } else if matches!(event.kind, ToolKind::Edit | ToolKind::Write) {
            Row::from(vec![
                paint(format!("+{}", event.added), ink.ok),
                paint(format!(" -{}", event.removed), ink.err),
            ])
        } else {
            Row::default()
        };
        let target = paint(subject.to_owned(), ink.text);
        let line = match self.format {
            EventFormat::Evidence if details => {
                let heading = Row::from(vec![
                    paint(format!(" {tag} "), ink.tag),
                    paint(format!("  {title}"), ink.bold),
                ]);
                return vec![
                    pair(heading, tail, width),
                    fit(Row::from(vec![paint("  ╱ ", ink.rule), target]), width),
                ];
            }
            EventFormat::Columns | EventFormat::Evidence => Row::from(vec![
                paint(format!("{tag:<5}"), ink.accent),
                paint("│ ", ink.rule),
                target,
            ]),
            EventFormat::Brief => Row::from(vec![
                paint(format!("{}  ", tag.to_lowercase()), ink.accent),
                target,
            ]),
            EventFormat::Sequence => Row::from(vec![
                paint(format!("{:02}  ", event.ordinal), ink.secondary),
                paint(format!("{tag:<5} "), ink.accent),
                target,
            ]),
        };
        vec![pair(line, tail, width)]
    }
}

fn file_range(target: &str) -> (&str, Option<(u32, u32)>) {
    if let Some((path, range)) = target.rsplit_once(':')
        && let Some((a, b)) = range.split_once("..")
        && let (Ok(a), Ok(b)) = (a.parse(), b.parse())
        && b >= a
    {
        return (path, Some((a, b)));
    }
    (target, None)
}
