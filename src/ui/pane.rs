//! A pane is a task report. Split panes, full-screen reports and SVG exports
//! all use the same record stream and never emulate a command entry area.
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders},
};

use crate::{
    agents::{AgentChromeTelemetry, BuiltinPersona, Transfer, chrome::fit},
    content::{AgentModality, MissionSpec},
    sim::{AgentWorker, DagNodeState, TaskAlert},
    theme::ThemePalette,
    ui::{alert_color, transcript},
    util::{display_width, short_filename},
};

fn ink(color: Color) -> Style {
    Style::default().fg(color)
}

fn badge(theme: &ThemePalette, color: Color) -> Style {
    ink(theme.pill_fg_on(color))
        .bg(color)
        .add_modifier(Modifier::BOLD)
}

pub(super) fn state(worker: &AgentWorker, theme: &ThemePalette) -> (String, Color) {
    if let Some(alert) = worker.alert {
        return (alert.label().into(), alert_color(alert, theme));
    }
    match worker.dag_state {
        DagNodeState::GateDone { .. } => ("DONE".into(), theme.ok),
        DagNodeState::Unlocking { .. } => ("TRANSFER".into(), theme.sync_fg()),
        DagNodeState::Waiting { blocker_slot, .. } => {
            (format!("WAIT · {blocker_slot:02}"), theme.fg_muted)
        }
        DagNodeState::Active { is_key_gate, .. } => {
            let persona = worker.persona();
            let frame = persona.spinner_frames[worker.spinner_tick % persona.spinner_frames.len()];
            let color = if is_key_gate {
                theme.key_gate_fg()
            } else {
                theme.adapt_accent(persona.accent)
            };
            (format!("{frame} {}", worker.phase.badge()), color)
        }
    }
}

pub fn render_agent_pane(
    frame: &mut Frame,
    area: Rect,
    worker: &AgentWorker,
    mission: &MissionSpec,
    is_focused: bool,
    theme: &ThemePalette,
) {
    if area.width < 6 || area.height < 3 {
        return;
    }
    let p = worker.persona();
    let accent = theme.adapt_accent(p.accent);
    let (status, color) = state(worker, theme);
    let border = if worker.alert.is_some() {
        color
    } else if is_focused {
        accent
    } else if worker.pulse_ms > 0 {
        theme.sync_fg()
    } else if worker.dag_state.is_key_gate() {
        theme.key_gate_fg()
    } else if worker.dag_state.is_waiting() {
        theme.border_muted
    } else {
        theme.border_focus
    };
    let w = usize::from(area.width - 2);
    let right = if display_width(&status) + 8 <= w {
        let style = if worker.alert.is_some() {
            badge(theme, color)
        } else {
            ink(color).add_modifier(Modifier::BOLD)
        };
        Line::styled(format!(" {status} "), style)
    } else if let Some(alert) = worker.alert {
        Line::styled(alert.symbol(), badge(theme, color))
    } else {
        Line::default()
    };
    let left_w = w.saturating_sub(right.width() + 1);
    let slot = if is_focused {
        badge(theme, accent)
    } else {
        ink(accent).add_modifier(Modifier::BOLD)
    };
    let title = fit(
        Line::from(vec![
            Span::styled(format!(" {:02} ", worker.slot_id), slot),
            Span::styled(
                format!(" {} ", worker.task.fitting(left_w.saturating_sub(6))),
                ink(theme.fg_bright).add_modifier(Modifier::BOLD),
            ),
        ]),
        left_w,
    );

    let mut bottom = Line::from(vec![
        Span::styled(format!(" {} {} ", p.glyph, p.id), ink(accent)),
        Span::styled(format!(" {} ", worker.role.handle), ink(theme.fg_muted)),
    ]);
    if worker.effective_modality() != AgentModality::Code && w > 32 {
        bottom.push_span(Span::styled(
            worker.modality_telemetry.compact_badge(),
            ink(theme.fg_muted),
        ));
    }
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(ink(border))
        .style(ink(theme.fg).bg(theme.panel_bg))
        .title_top(title)
        .title_top(right.right_aligned())
        .title_bottom(fit(bottom, w));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    render_session(frame, inner, worker, mission, theme, false);
}

fn draw(frame: &mut Frame, area: Rect, y: u16, line: Line<'static>) {
    if y < area.height {
        frame.render_widget(
            fit(line, usize::from(area.width)),
            Rect::new(area.x, area.y + y, area.width, 1),
        );
    }
}

pub(super) fn render_session(
    frame: &mut Frame,
    mut area: Rect,
    worker: &AgentWorker,
    mission: &MissionSpec,
    theme: &ThemePalette,
    fullscreen: bool,
) {
    if area.is_empty() {
        return;
    }
    let p = worker.persona();
    let tel = worker.chrome_telemetry(mission);
    if fullscreen {
        frame.render_widget(
            Block::default().style(ink(theme.fg).bg(theme.panel_bg)),
            area,
        );
        let (label, color) = state(worker, theme);
        draw(
            frame,
            area,
            0,
            Line::from(vec![
                Span::styled(" imbusy · DEMO ", badge(theme, theme.accent_primary)),
                Span::styled(
                    format!(" {label} "),
                    ink(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "  {}   ",
                        worker
                            .task
                            .fitting(usize::from(area.width.saturating_sub(32)))
                    ),
                    ink(theme.fg_bright),
                ),
                Span::styled(p.display_name, ink(theme.fg_muted)),
            ])
            .style(Style::default().bg(theme.header_bg)),
        );
        area.y += 1;
        area.height -= 1;
    }
    // A wide index is anchored to the left of the event log. Other layouts
    // retain the full width, especially the paired source comparison.
    if p.layout == BuiltinPersona::Sidebar && area.width >= 98 && area.height >= 16 {
        let size = (area.width / 4).clamp(28, 44);
        let index = Rect::new(area.x, area.y, size, area.height);
        render_index(frame, index, worker, &tel, theme);
        area.x += size;
        area.width -= size;
    }
    if area.width >= 32 {
        area.x += 1;
        area.width -= 2;
    }
    let width = usize::from(area.width);
    let status = if worker.scroll_up > 0 {
        Some(Line::styled(
            format!("History   ↑ {}    End · latest", worker.scroll_up),
            ink(theme.warn),
        ))
    } else if let Some(alert) = worker.alert {
        let text = match alert {
            TaskAlert::Blocked(by) => format!("Waiting for {by}"),
            TaskAlert::Failed(issue) => format!("Failed · {issue}"),
            TaskAlert::Retrying(step) => format!("Retry · {step}"),
        };
        Some(Line::styled(
            text,
            ink(alert_color(alert, theme)).add_modifier(Modifier::BOLD),
        ))
    } else if area.height >= 5 && width >= 16 {
        Some(p.render_status(&tel, area.width, theme))
    } else {
        None
    };
    let end = area.height.saturating_sub(u16::from(status.is_some()));
    let budget = match end {
        0..=6 => 0,
        7..=11 => 1,
        _ => 2,
    };
    let summary = p.render_summary(&tel, area.width, budget, theme);
    let mut top = summary.len() as u16;
    for (i, row) in summary.into_iter().enumerate() {
        draw(frame, area, i as u16, row);
    }
    if top > 0 && end >= 13 {
        draw(
            frame,
            area,
            top,
            Line::styled("─".repeat(width), ink(theme.border_muted)),
        );
        top += 1;
    }
    let log = transcript::visible_history(worker, width, usize::from(end - top), theme);
    for (i, row) in log.into_iter().enumerate() {
        draw(frame, area, top + i as u16, row);
    }
    if let Some(row) = status {
        draw(frame, area, end, row);
    }
}

fn render_index(
    frame: &mut Frame,
    area: Rect,
    worker: &AgentWorker,
    tel: &AgentChromeTelemetry<'_>,
    theme: &ThemePalette,
) {
    let accent = theme.adapt_accent(worker.persona().accent);
    frame.render_widget(
        Block::default().style(ink(theme.fg).bg(theme.composer_bg)),
        area,
    );
    let inner = Rect::new(area.x + 1, area.y + 1, area.width - 2, area.height - 2);
    let owner = match tel.transfer {
        Transfer::Queued { owner, .. } | Transfer::Incoming { owner, .. } => {
            format!("From {owner}")
        }
        Transfer::Running { waiting } => format!("{waiting} waiting"),
        Transfer::Sent { recipients } => format!("{recipients} released"),
    };
    for (i, (label, value)) in [
        ("ASSIGNMENT", worker.task.short),
        ("OWNER", tel.role_tag),
        ("HANDOFF", owner.as_str()),
        ("FILE", short_filename(tel.active_file)),
        ("BRANCH", tel.branch),
    ]
    .into_iter()
    .enumerate()
    {
        draw(
            frame,
            inner,
            (i * 3) as u16,
            Line::styled(label, ink(accent).add_modifier(Modifier::BOLD)),
        );
        draw(
            frame,
            inner,
            (i * 3 + 1) as u16,
            Line::styled(value.to_owned(), ink(theme.fg_bright)),
        );
    }
}
