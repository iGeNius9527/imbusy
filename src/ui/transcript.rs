//! Render from the tail by *physical* line count. Scroll offsets remain indices
//! into the simulation's bounded semantic history, even with multi-row tools.

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};
use unicode_width::UnicodeWidthChar;

use crate::{
    agents::{
        BuiltinPersona, EventFormat, PersonaSpec,
        chrome::{fit, tools::ToolCall},
    },
    sim::{AgentWorker, worker::TranscriptRow},
    theme::ThemePalette,
    ui::highlight::highlight_patch,
};

type Row = Line<'static>;

pub fn render_worker_transcript(
    worker: &AgentWorker,
    max_lines: usize,
    theme: &ThemePalette,
) -> Vec<Row> {
    visible_history(worker, 120, max_lines, theme)
}

pub(super) fn visible_history(
    worker: &AgentWorker,
    width: usize,
    max_lines: usize,
    theme: &ThemePalette,
) -> Vec<Row> {
    if max_lines == 0 || width == 0 {
        return vec![];
    }
    let active = worker
        .active_streaming_row()
        .filter(|_| worker.dag_state.is_active() && worker.scroll_up == 0);
    let log = History {
        worker,
        active,
        theme,
        width,
    };
    let mut end =
        worker.rows.len().saturating_sub(worker.scroll_up) + usize::from(active.is_some());
    let mut out = Vec::with_capacity(max_lines.min(worker.rows.len() + 8));
    while end > 0 && out.len() < max_lines {
        end -= 1;
        let (row, partial) = log.at(end).expect("index within visible history");
        let remaining = max_lines - out.len();
        let persona = worker.persona();
        match row {
            TranscriptRow::Tool { .. } => {
                let detailed = remaining >= 3 && max_lines >= 6 && width >= 28;
                out.extend(
                    log.tool(end, width, detailed)
                        .into_iter()
                        .rev()
                        .take(remaining),
                );
            }
            TranscriptRow::Prompt(text) => {
                // Stream the assignment in the log itself. It is never a fake input field.
                let text = slice_chars(text, partial);
                let tag = if width < 22 { "» " } else { "Brief  " };
                let indent = tag.chars().count();
                let parts = wrap_words(&text, width.saturating_sub(indent));
                let n = parts.len();
                for (i, part) in parts.into_iter().enumerate().rev().take(remaining) {
                    let mut line = Row::from(vec![
                        Span::styled(
                            if i == 0 {
                                tag.into()
                            } else {
                                " ".repeat(indent)
                            },
                            Style::default()
                                .fg(theme.adapt_accent(persona.accent))
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(part.to_owned(), Style::default().fg(theme.fg_bright)),
                    ]);
                    if partial.is_some() && i + 1 == n {
                        line.push_span(Span::styled(
                            "▍",
                            Style::default().fg(theme.accent_primary),
                        ));
                    }
                    out.push(line);
                }
            }
            TranscriptRow::StaticCode { raw, .. }
                if raw.starts_with('+')
                    && persona.layout == BuiltinPersona::Patch
                    && width >= 78 =>
            {
                if let Some(start) = log.comparison(end, remaining, &mut out) {
                    end = start;
                } else {
                    out.push(log.line(end, width));
                }
            }
            TranscriptRow::StaticCode { raw, .. }
                if raw.starts_with("@@")
                    && (width < 46 || persona.format == EventFormat::Brief) => {}
            _ => out.push(log.line(end, width)),
        }
    }
    out.into_iter().rev().map(|line| fit(line, width)).collect()
}

/// A virtual final record exposes the partially typed line without mutating scrollback.
struct History<'a> {
    worker: &'a AgentWorker,
    active: Option<(&'a TranscriptRow, usize)>,
    theme: &'a ThemePalette,
    width: usize,
}

impl History<'_> {
    fn at(&self, index: usize) -> Option<(&TranscriptRow, Option<usize>)> {
        if index == self.worker.rows.len() {
            self.active.map(|(row, n)| (row, Some(n)))
        } else {
            self.worker.rows.get(index).map(|row| (row, None))
        }
    }

    fn tool(&self, index: usize, width: usize, detailed: bool) -> Vec<Row> {
        let Some((
            TranscriptRow::Tool {
                kind,
                target,
                added,
                removed,
            },
            _,
        )) = self.at(index)
        else {
            return vec![];
        };
        // Restrict the result to the command's contiguous output. Scrolling
        // back must not reveal the outcome of a later run.
        let boundary = self.worker.rows.len().saturating_sub(self.worker.scroll_up);
        let mut outcome = None;
        if *kind == crate::agents::ToolKind::Bash {
            for i in index + 1..boundary {
                let Some((TranscriptRow::ShellOut { is_ok, is_err, .. }, _)) = self.at(i) else {
                    break;
                };
                if *is_err {
                    outcome = Some(false);
                    break;
                }
                if *is_ok {
                    outcome = Some(true);
                }
            }
        }
        let ordinal = if self.worker.persona().format == EventFormat::Sequence {
            self.worker
                .rows
                .iter()
                .take(index)
                .filter(|r| matches!(r, TranscriptRow::Tool { .. }))
                .count()
                + 1
        } else {
            0
        };
        let tool = ToolCall {
            kind: *kind,
            target,
            added: *added,
            removed: *removed,
            outcome,
            ordinal,
        };
        self.worker
            .persona()
            .tool_rows(&tool, width, detailed, self.theme)
    }

    fn line(&self, index: usize, width: usize) -> Row {
        let (row, partial) = self.at(index).expect("index within visible history");
        render_row(row, partial, self.worker.persona(), width, self.theme)
    }

    /// Pair a run of deletions with the additions immediately following it.
    /// Each side keeps its own gutter. A short viewport shows the most recent
    /// lines, just like the single-column log. No look-ahead beyond scrollback.
    fn comparison(&self, end: usize, remaining: usize, out: &mut Vec<Row>) -> Option<usize> {
        let starts = |index, sign: char| {
            matches!(self.at(index),
            Some((TranscriptRow::StaticCode { raw, line_no: Some(_), .. }, _)) if raw.starts_with(sign))
        };
        let mut split = end + 1;
        while split > 0 && starts(split - 1, '+') {
            split -= 1;
        }
        let mut start = split;
        while start > 0 && starts(start - 1, '-') {
            start -= 1;
        }
        if start == split || split > end {
            return None;
        }
        let left = (self.width - 3) / 2;
        let right = self.width - left - 3;
        let count = (split - start).max(end + 1 - split);
        let column = |row: Option<Row>, w| {
            let mut row = fit(row.unwrap_or_default(), w);
            let bg = row.style.bg.unwrap_or(self.theme.panel_bg);
            row.push_span(Span::styled(
                " ".repeat(w - row.width()),
                Style::default().bg(bg),
            ));
            row
        };
        let join = |mut a: Row, b: Row| {
            a.style = Style::default();
            a.push_span(Span::styled(
                " │ ",
                Style::default().fg(self.theme.border_focus),
            ));
            a.spans.extend(b.spans);
            a
        };
        for i in (0..count).rev().take(remaining) {
            out.push(join(
                column(
                    (start + i < split).then(|| self.line(start + i, left)),
                    left,
                ),
                column(
                    (split + i <= end).then(|| self.line(split + i, right)),
                    right,
                ),
            ));
        }
        if remaining > count {
            out.push(join(
                Row::from(Span::styled(
                    format!("{:<left$}", "Before"),
                    Style::default().fg(self.theme.diff_del_fg),
                )),
                Row::from(Span::styled(
                    "After",
                    Style::default().fg(self.theme.diff_add_fg),
                )),
            ));
        }
        Some(start)
    }
}

fn wrap_words(mut text: &str, width: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    // Break a long path or a prompt without spaces at the cell limit. Prefer
    // the last space for ordinary prose and keep UTF-8 boundaries intact.
    loop {
        let mut cols = 0;
        let mut space = None;
        let mut path_break = None;
        let split = text.char_indices().find_map(|(i, ch)| {
            if ch == ' ' && i > 0 {
                space = Some(i);
            }
            cols += ch.width().unwrap_or(0);
            if cols <= width && matches!(ch, '/' | '\\' | '-') {
                path_break = Some(i + 1);
            }
            (cols > width).then_some(space.or(path_break).unwrap_or(i))
        });
        let Some(at) = split.filter(|&i| i > 0) else {
            break;
        };
        parts.push(&text[..at]);
        text = text[at..].trim_start();
        if text.is_empty() {
            return parts;
        }
    }
    parts.push(text);
    parts
}

fn render_row(
    row: &TranscriptRow,
    partial_chars: Option<usize>,
    persona: &'static PersonaSpec,
    width: usize,
    theme: &ThemePalette,
) -> Line<'static> {
    let p_acc = theme.adapt_accent(persona.accent);
    let p_sec = theme.adapt_accent(persona.secondary);
    let rail = ("", p_acc);
    let cursor = if partial_chars.is_some() {
        Some(Span::styled("▍", Style::default().fg(p_acc)))
    } else {
        None
    };

    match row {
        TranscriptRow::Blank => Line::raw(""),
        TranscriptRow::Tool { .. } | TranscriptRow::Prompt(_) => {
            unreachable!("rendered as a group")
        }
        TranscriptRow::ShellOut {
            text,
            is_ok,
            is_err,
        } => {
            let (tag, fg) = if *is_err {
                ("ERR", theme.err)
            } else if *is_ok {
                ("OK ", theme.ok)
            } else {
                ("   ", theme.fg_muted)
            };
            Line::from(vec![
                Span::styled(
                    format!(" {tag}  "),
                    Style::default().fg(fg).add_modifier(Modifier::BOLD),
                ),
                Span::styled(text.replace('\t', "  "), Style::default().fg(fg)),
            ])
        }
        TranscriptRow::GateUnblocked {
            gate_label,
            from_slot,
            from_handle,
            from_persona,
            artifact,
        } => Line::from(vec![
            Span::styled(
                format!("IN   {gate_label}  "),
                Style::default()
                    .fg(theme.sync_fg())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("#{from_slot:02} {from_handle} · {from_persona} → "),
                Style::default().fg(theme.fg_bright),
            ),
            Span::styled(
                artifact.clone(),
                Style::default()
                    .fg(theme.key_gate_fg())
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        TranscriptRow::GateCompletedBanner {
            gate_label,
            artifact,
            unlocked_desc,
        } => Line::from(vec![
            Span::styled(
                format!("OUT  {gate_label}  "),
                Style::default()
                    .fg(theme.key_gate_fg())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{artifact} → "),
                Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
            ),
            Span::styled(unlocked_desc.clone(), Style::default().fg(theme.fg_muted)),
        ]),
        TranscriptRow::ThinkingHeader {
            verb_idx,
            secs_tenths,
        } => {
            let names = ["Review", "Assumptions", "Notes", "Approach"];
            let secs = f32::from(*secs_tenths) / 10.0;
            Line::from(vec![
                Span::styled(names[verb_idx % names.len()], Style::default().fg(p_sec)),
                Span::styled(format!("  {secs:.1}s"), Style::default().fg(theme.fg_muted)),
            ])
        }
        TranscriptRow::ThinkingTrace(text) => {
            let mut line = Row::from(vec![
                Span::styled("  / ", Style::default().fg(p_sec)),
                Span::styled(
                    slice_chars(text, partial_chars),
                    Style::default()
                        .fg(theme.fg_muted)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]);
            if let Some(c) = cursor {
                line.push_span(c);
            }
            line
        }
        TranscriptRow::StaticCode { lang, line_no, raw } => {
            let shown = slice_chars(raw, partial_chars);
            let mut line = highlight_patch(
                &shown,
                *lang,
                *line_no,
                rail,
                Some(persona.format),
                width,
                theme,
            );
            if let Some(c) = cursor {
                line.spans.push(c);
            }
            line
        }
        TranscriptRow::Commit { hash, summary } => {
            let shown = slice_chars(summary, partial_chars);
            let mut spans = vec![
                Span::styled(
                    "  ✓ ",
                    Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("[{hash}] "),
                    Style::default().fg(p_acc).add_modifier(Modifier::BOLD),
                ),
                Span::styled(shown, Style::default().fg(theme.fg_bright)),
            ];
            if let Some(c) = cursor {
                spans.push(c);
            }
            Line::from(spans)
        }
        TranscriptRow::ProseSection { heading, body } => {
            let shown = slice_chars(body, partial_chars);
            let mut spans = Vec::with_capacity(5);
            spans.push(Span::styled("  ▎ ", Style::default().fg(p_acc)));
            if let Some(h) = heading {
                spans.push(Span::styled(
                    format!("[{h}] "),
                    Style::default().fg(p_sec).add_modifier(Modifier::BOLD),
                ));
            }
            spans.push(Span::styled(shown, Style::default().fg(theme.fg)));
            if let Some(c) = cursor {
                spans.push(c);
            }
            Line::from(spans)
        }
        TranscriptRow::ImageCanvasRow {
            palette_id,
            row_idx,
            total_rows,
        } => render_halfblock_image_row(*palette_id, *row_idx, *total_rows, p_acc, theme),
        TranscriptRow::VideoFilmstripRow {
            shot_idx,
            fps,
            note,
            seed,
        } => render_video_filmstrip_row(*shot_idx, *fps, note, *seed, p_acc, theme),
        TranscriptRow::AudioWaveformRow { label, seed } => {
            render_audio_waveform_row(label, *seed, p_acc, theme)
        }
        TranscriptRow::ModalityExport {
            modality,
            uri,
            caption,
        } => {
            let shown = slice_chars(caption, partial_chars);
            let mut spans = vec![
                Span::styled(
                    format!("  {} [{} LOCKED] ", modality.icon(), modality.badge()),
                    Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{} · ", crate::util::short_filename(uri)),
                    Style::default().fg(p_acc).add_modifier(Modifier::BOLD),
                ),
                Span::styled(shown, Style::default().fg(theme.fg_bright)),
            ];
            if let Some(c) = cursor {
                spans.push(c);
            }
            Line::from(spans)
        }
    }
}

/// Renders a 24-column `2×`-vertical-resolution half-block (`▀`) procedural latent-diffusion preview row!
fn render_halfblock_image_row(
    palette_id: u8,
    row_idx: u8,
    total_rows: u8,
    accent: Color,
    theme: &ThemePalette,
) -> Line<'static> {
    let cols = 22usize;
    let total_sub_y = (total_rows.max(1) as f32) * 2.0;
    let mut spans = Vec::with_capacity(cols + 4);
    spans.push(Span::styled("  ▐", Style::default().fg(theme.border_focus)));

    for x in 0..cols {
        let u = (x as f32) / (cols as f32);
        let v_top = (f32::from(row_idx) * 2.0) / total_sub_y;
        let v_bot = (f32::from(row_idx) * 2.0 + 1.0) / total_sub_y;
        let top = sample_procedural_keyframe(palette_id, u, v_top);
        let bot = sample_procedural_keyframe(palette_id, u, v_bot);
        spans.push(Span::styled("▀", Style::default().fg(top).bg(bot)));
    }

    let step_done = ((u32::from(row_idx) + 1) * 32) / u32::from(total_rows.max(1));
    spans.push(Span::styled("▌ ", Style::default().fg(theme.border_focus)));
    spans.push(Span::styled(
        format!(
            "tile {}/{} · denoise {step_done}/32",
            row_idx + 1,
            total_rows
        ),
        Style::default().fg(accent),
    ));
    Line::from(spans)
}

fn sample_procedural_keyframe(palette_id: u8, u: f32, v: f32) -> Color {
    // Smooth procedural gradients + glowing horizon / architectural silhouette
    let dx = u - 0.5;
    let dy = v - 0.48;
    let radial = (1.0 - (dx * dx * 3.2 + dy * dy * 4.0).sqrt()).clamp(0.0, 1.0);
    let ribbon = (1.0 - ((v - (0.52 + 0.18 * (u * 5.5).sin())).abs() * 6.5)).clamp(0.0, 1.0);

    let (r, g, b) = match palette_id % 3 {
        // Palette 0: Warm TVA Chrono-Loom Amber & Obsidian Glass
        0 => (
            (18.0 + 225.0 * radial.powf(1.4) + 80.0 * ribbon).clamp(0.0, 255.0) as u8,
            (24.0 + 158.0 * radial.powf(1.7) + 110.0 * ribbon).clamp(0.0, 255.0) as u8,
            (38.0 + 72.0 * (1.0 - v) + 95.0 * ribbon).clamp(0.0, 255.0) as u8,
        ),
        // Palette 1: Daylight Architectural Studio & Cobalt Horizon
        1 => (
            (218.0 - 90.0 * v + 32.0 * radial).clamp(0.0, 255.0) as u8,
            (224.0 - 72.0 * v + 24.0 * ribbon).clamp(0.0, 255.0) as u8,
            (236.0 - 38.0 * v + 18.0 * radial).clamp(0.0, 255.0) as u8,
        ),
        // Palette 2: Viridian Emerald & Gold Editorial Vellum
        _ => (
            (32.0 + 186.0 * (1.0 - v) * 0.6 + 98.0 * radial).clamp(0.0, 255.0) as u8,
            (84.0 + 142.0 * ribbon + 64.0 * radial).clamp(0.0, 255.0) as u8,
            (76.0 + 112.0 * u * 0.7 + 52.0 * ribbon).clamp(0.0, 255.0) as u8,
        ),
    };
    Color::Rgb(r, g, b)
}

fn render_video_filmstrip_row(
    shot_idx: u8,
    fps: u8,
    note: &str,
    seed: u8,
    accent: Color,
    theme: &ThemePalette,
) -> Line<'static> {
    let mut spans = Vec::with_capacity(12);
    spans.push(Span::styled("  ▐", Style::default().fg(theme.border_focus)));
    for f in 0..4u8 {
        let u = f32::from((f + seed) % 5) * 0.22;
        let c_top = sample_procedural_keyframe(seed, u, 0.35);
        let c_bot = sample_procedural_keyframe(seed, u + 0.15, 0.68);
        spans.push(Span::styled("▀▀", Style::default().fg(c_top).bg(c_bot)));
        if f < 3 {
            spans.push(Span::styled("┆", Style::default().fg(theme.fg_dim)));
        }
    }
    spans.push(Span::styled("▌ ", Style::default().fg(theme.border_focus)));
    spans.push(Span::styled(
        format!("SHOT {shot_idx:02}@{fps}fps "),
        Style::default().fg(accent).add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::styled(
        note.to_string(),
        Style::default().fg(theme.fg_muted),
    ));
    Line::from(spans)
}

fn render_audio_waveform_row(
    label: &str,
    seed: u8,
    accent: Color,
    theme: &ThemePalette,
) -> Line<'static> {
    const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let mut wave = String::with_capacity(20 * 3);
    for i in 0..18u8 {
        let phase = usize::from(i.wrapping_mul(5).wrapping_add(seed.wrapping_mul(3)));
        let level = ((phase ^ (phase >> 2)) + usize::from(i % 4)) % BARS.len();
        wave.push(BARS[level]);
    }
    Line::from(vec![
        Span::styled(
            "  ♫ ",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("{wave} "),
            Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
        ),
        Span::styled(label.to_string(), Style::default().fg(theme.fg)),
    ])
}

fn slice_chars(s: &str, limit: Option<usize>) -> String {
    match limit {
        None => s.to_string(),
        Some(n) => s.chars().take(n).collect(),
    }
}
