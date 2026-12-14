//! Sprint issues and dependencies (`issues`).
//!
//! Visualizes multi-agent collaboration from a **Task / Issue Management perspective**:
//! structured ticket keys (`NEB-342`, `LUM-343`), priority tiers (`P0 ★`, `P1 ▲`, `P2 ·`),
//! multi-modal output badges (`CODE`, `TEXT`, `IMG`, `VID`, `AUD`), named dependencies and
//! issue links, story points, and progressive causal wires.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::{
    collab::{
        CollabPerspective, CollabSnapshot, CollabStageLayout, CollabView, FlowLane, TaskPriority,
        TaskTicket, project_task_tickets,
    },
    content::AgentModality,
    theme::ThemePalette,
    util::{display_width, truncate_to_width},
};

pub struct JiraMatrixView;

impl CollabView for JiraMatrixView {
    fn id(&self) -> &'static str {
        "issues"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["jira", "tickets", "linear", "backlog"]
    }

    fn quick_toggle_key(&self) -> Option<char> {
        Some('i')
    }

    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::TaskCentric
    }

    fn short_label(&self) -> &'static str {
        "issues"
    }

    fn topology_tag(&self) -> &'static str {
        "Issue Table"
    }

    fn title(&self) -> &'static str {
        "Sprint Issue & Blocker Matrix"
    }

    fn description(&self) -> &'static str {
        "Task-centric issue table with ticket keys, P0..P2 priorities, modality metrics & blocker links"
    }

    fn stage_layout(&self, stage_rect: Rect, agent_count: usize) -> CollabStageLayout {
        if stage_rect.height >= 16 && stage_rect.width >= 60 {
            let desired = (agent_count as u16 + 4).clamp(10, 22);
            let max_deck = (stage_rect.height * 46 / 100).clamp(10, 22);
            CollabStageLayout::TopDeck {
                height: desired.min(max_deck),
            }
        } else {
            CollabStageLayout::AgentsOnly
        }
    }

    fn render(
        &self,
        frame: &mut Frame,
        collab_rect: Rect,
        snapshot: &CollabSnapshot<'_>,
        _agent_pane_rects: &[Rect],
        theme: &ThemePalette,
    ) {
        render_jira_issue_table(frame, collab_rect, snapshot, theme);
    }
}

pub fn modality_badge_color(modality: AgentModality, theme: &ThemePalette) -> Color {
    let raw = match modality {
        AgentModality::Code => Color::Rgb(96, 165, 250),
        AgentModality::Text => Color::Rgb(234, 179, 8),
        AgentModality::Image => Color::Rgb(236, 72, 153),
        AgentModality::Video => Color::Rgb(56, 189, 248),
        AgentModality::Audio => Color::Rgb(34, 197, 94),
    };
    theme.adapt_accent(raw)
}

fn render_jira_issue_table(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 48 || area.height < 6 {
        return;
    }

    let tickets = project_task_tickets(snap);
    let total_pts: u32 = tickets.iter().map(|t| u32::from(t.story_points)).sum();
    let done_pts: u32 = tickets
        .iter()
        .filter(|t| t.lane == FlowLane::MergedDone)
        .map(|t| u32::from(t.story_points))
        .sum();
    let p0_cnt = tickets
        .iter()
        .filter(|t| t.priority == TaskPriority::P0Blocker && t.lane != FlowLane::MergedDone)
        .count();

    let outer_bdr = if snap.pulse_flare > 0.4 {
        theme.sync_fg()
    } else {
        theme.border_focus
    };
    let table_bg = if theme.is_light {
        Color::Rgb(248, 246, 240)
    } else {
        Color::Rgb(14, 17, 26)
    };
    let hdr_row_bg = if theme.is_light {
        Color::Rgb(234, 231, 222)
    } else {
        Color::Rgb(23, 27, 40)
    };

    let right_summary =
        format!(" Burnup: {done_pts}/{total_pts} SP · Active P0: {p0_cnt} · [i/f/w/g/b]:view ");

    let (left, right) =
        super::board_title(" ❖ SPRINT ISSUES ", right_summary, area.width, snap, theme);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(outer_bdr))
        .style(Style::default().bg(table_bg).fg(theme.fg))
        .title_top(left)
        .title_top(right);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 2 || inner.width < 40 {
        return;
    }

    let w = inner.width as usize;
    let max_rows = inner.height as usize;
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(max_rows);

    // Table Column Header Row
    let col_hdr = if w >= 128 {
        format!(
            " {:<38}{:<15}{:<10}{:<6}{:<7}{:<21}{}",
            "TASK", "STATUS", "KEY", "PRI", "TYPE", "ASSIGNEE", "DEPENDENCY / CHECK"
        )
    } else if w >= 88 {
        format!(
            " {:<26}{:<13}{:<10}{:<15}{}",
            "TASK", "STATUS", "KEY", "ASSIGNEE", "DEPENDENCY / CHECK"
        )
    } else {
        format!(" {:<21}{:<11}{}", "TASK", "STATUS", "DEPENDENCY / CHECK")
    };
    let hdr_padded = format!(
        "{col_hdr}{}",
        " ".repeat(w.saturating_sub(display_width(&col_hdr)))
    );
    lines.push(Line::from(vec![Span::styled(
        truncate_to_width(&hdr_padded, w),
        Style::default()
            .fg(theme.fg_bright)
            .bg(hdr_row_bg)
            .add_modifier(Modifier::BOLD),
    )]));

    let avail_ticket_rows = max_rows.saturating_sub(1);
    let show_overflow_note = tickets.len() > avail_ticket_rows && avail_ticket_rows >= 3;
    let take_n = if show_overflow_note {
        avail_ticket_rows - 1
    } else {
        avail_ticket_rows
    };

    for (row_i, ticket) in tickets.iter().take(take_n).enumerate() {
        lines.push(format_ticket_row(ticket, row_i, w, table_bg, theme));
    }

    if show_overflow_note {
        let rem = tickets.len() - take_n;
        lines.push(Line::from(vec![Span::styled(
            format!(
                "  … +{rem} additional sprint tickets synced in live agent terminals below (press z on any pane to inspect)"
            ),
            Style::default()
                .fg(theme.fg_muted)
                .add_modifier(Modifier::ITALIC),
        )]));
    }

    frame.render_widget(Paragraph::new(lines), inner);
}

fn format_ticket_row(
    t: &TaskTicket<'_>,
    row_i: usize,
    w: usize,
    base_bg: Color,
    theme: &ThemePalette,
) -> Line<'static> {
    let row_bg = if t.is_focused {
        if theme.is_light {
            Color::Rgb(230, 236, 248)
        } else {
            Color::Rgb(24, 30, 46)
        }
    } else if row_i % 2 == 1 {
        if theme.is_light {
            Color::Rgb(243, 240, 233)
        } else {
            Color::Rgb(17, 20, 31)
        }
    } else {
        base_bg
    };

    let ptr = if t.is_focused { "▸" } else { " " };
    let pri_col = match t.priority {
        TaskPriority::P0Blocker => theme.key_gate_fg(),
        TaskPriority::P1Critical => theme.accent_primary,
        TaskPriority::P2Standard => theme.fg_muted,
    };
    let mod_col = modality_badge_color(t.modality, theme);

    let (status, status_col) = if let Some(alert) = t.alert {
        (alert.label(), crate::ui::alert_color(alert, theme))
    } else {
        match t.lane {
            FlowLane::InProgress => ("IN PROGRESS", theme.key_gate_fg()),
            FlowLane::VerifyingHandoff => ("IN REVIEW", theme.sync_fg()),
            FlowLane::Blocked => ("QUEUED", theme.wait_fg()),
            FlowLane::MergedDone => ("DONE", theme.ok),
        }
    };
    let (name_w, status_w) = if w >= 128 {
        (38, 15)
    } else if w >= 88 {
        (26, 13)
    } else {
        (21, 11)
    };
    let cell = |value: &str, size: usize, fg: Color| {
        let value = truncate_to_width(value, size - 1);
        let pad = " ".repeat(size.saturating_sub(display_width(&value)));
        Span::styled(format!("{value}{pad}"), Style::default().fg(fg).bg(row_bg))
    };
    let mut spans = vec![
        cell(
            &format!("{ptr}{}", t.task.fitting(name_w - 1)),
            name_w + 1,
            theme.fg_bright,
        )
        .add_modifier(Modifier::BOLD),
        cell(status, status_w, status_col).add_modifier(Modifier::BOLD),
    ];
    if w >= 88 {
        spans.push(cell(t.ticket_key, 10, theme.fg_muted));
        if w >= 128 {
            spans.push(cell(t.priority.badge(), 6, pri_col));
            spans.push(cell(t.modality.badge(), 7, mod_col));
            spans.push(cell(
                &format!("{} {}", t.agent_cli, t.assignee_handle),
                21,
                theme.fg,
            ));
        } else {
            spans.push(cell(t.assignee_handle, 15, theme.fg));
        }
    }
    let used = spans.iter().map(Span::width).sum();
    spans.extend(format_dependency_wire_cell(
        t,
        w.saturating_sub(used),
        row_bg,
        theme,
    ));
    pad_row(&mut spans, w, row_bg);
    Line::from(spans)
}

fn format_dependency_wire_cell(
    t: &TaskTicket<'_>,
    budget: usize,
    row_bg: Color,
    theme: &ThemePalette,
) -> Vec<Span<'static>> {
    if budget < 8 {
        return Vec::new();
    }
    let wire_len = 7usize.min(budget / 3).max(3);
    let wire_col = if let Some(a) = t.alert {
        crate::ui::alert_color(a, theme)
    } else {
        match t.lane {
            FlowLane::MergedDone => theme.ok,
            FlowLane::VerifyingHandoff => theme.sync_fg(),
            FlowLane::InProgress if t.priority == TaskPriority::P0Blocker => theme.key_gate_fg(),
            FlowLane::InProgress => theme.accent_primary,
            FlowLane::Blocked => theme.wait_fg(),
        }
    };

    let mut spans = Vec::with_capacity(5);
    if t.lane == FlowLane::MergedDone {
        spans.push(Span::styled(
            format!("{} ", "━".repeat(wire_len)),
            Style::default().fg(theme.ok).bg(row_bg),
        ));
    } else {
        let tip = ((t.flow_reach.clamp(0.0, 1.0) * (wire_len.saturating_sub(1) as f32)).round()
            as usize)
            .min(wire_len - 1);
        spans.push(Span::styled(
            "━".repeat(tip),
            Style::default().fg(wire_col).bg(row_bg),
        ));
        spans.push(Span::styled(
            "✦",
            Style::default()
                .fg(wire_col)
                .bg(row_bg)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!("{} ", "╌".repeat(wire_len.saturating_sub(tip + 1))),
            Style::default().fg(theme.fg_dim).bg(row_bg),
        ));
    }

    let note_budget = budget.saturating_sub(wire_len + 1);
    let note = match (t.alert, t.lane, t.parent_task) {
        (Some(crate::sim::TaskAlert::Blocked(by)), _, _) => format!("← {by}"),
        (Some(alert), _, _) => alert.detail().to_owned(),
        (_, FlowLane::Blocked, Some(parent)) => format!("← {parent}"),
        (_, FlowLane::VerifyingHandoff, Some(parent)) => format!("Receiving {parent}"),
        (_, FlowLane::VerifyingHandoff, _) => "Running checks".to_owned(),
        (_, FlowLane::InProgress, _) if t.downstream_dependents > 0 => {
            format!("{} waiting · {}", t.downstream_dependents, t.short_artifact)
        }
        _ => format!("{} · {}", t.short_artifact, t.telemetry.compact_badge()),
    };
    spans.push(Span::styled(
        truncate_to_width(&note, note_budget),
        Style::default().fg(wire_col).bg(row_bg),
    ));
    spans
}

fn pad_row(spans: &mut Vec<Span<'static>>, target_w: usize, row_bg: Color) {
    let used: usize = spans
        .iter()
        .map(|s| display_width(s.content.as_ref()))
        .sum();
    if used < target_w {
        spans.push(Span::styled(
            " ".repeat(target_w - used),
            Style::default().bg(row_bg),
        ));
    }
}
