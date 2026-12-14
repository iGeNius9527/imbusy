//! Workflow view. Typed ports connect task stages from the first input to the final merge.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::{
    collab::{
        CollabPerspective, CollabSnapshot, CollabStageLayout, CollabView, EdgeFlowState, FlowLane,
        WorkflowPortNode, WorkflowStageColumn, project_workflow_columns,
    },
    theme::ThemePalette,
    ui::{loom::stage_color_themed, views::jira_matrix::modality_badge_color},
    util::{display_width, truncate_to_width},
};

pub struct WorkflowPipelineView;

impl CollabView for WorkflowPipelineView {
    fn id(&self) -> &'static str {
        "workflow"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["pipeline", "comfy", "n8n", "dataflow"]
    }

    fn quick_toggle_key(&self) -> Option<char> {
        Some('f')
    }

    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::WorkflowCentric
    }

    fn short_label(&self) -> &'static str {
        "workflow-pipe"
    }

    fn topology_tag(&self) -> &'static str {
        "Node Graph"
    }

    fn title(&self) -> &'static str {
        "Multi-Modal Workflow & Port Pipeline"
    }

    fn description(&self) -> &'static str {
        "Workflow-centric node & typed-modality I/O pipeline (Text -> Image -> Video/Audio -> Code)"
    }

    fn stage_layout(&self, stage_rect: Rect, _agent_count: usize) -> CollabStageLayout {
        if stage_rect.height >= 16 && stage_rect.width >= 64 {
            let height = (stage_rect.height * 46 / 100).clamp(11, 23);
            CollabStageLayout::TopDeck { height }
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
        render_workflow_pipeline(frame, collab_rect, snapshot, theme);
    }
}

fn render_workflow_pipeline(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 52 || area.height < 8 {
        return;
    }

    let columns = project_workflow_columns(snap);
    if columns.is_empty() {
        return;
    }

    let outer_bdr = if snap.pulse_flare > 0.4 {
        theme.sync_fg()
    } else {
        theme.border_focus
    };
    let deck_bg = if theme.is_light {
        Color::Rgb(242, 239, 231)
    } else {
        Color::Rgb(13, 17, 25)
    };

    // Count distinct active modalities in this workflow
    let mut mod_list: Vec<&str> = Vec::new();
    for n in &snap.nodes {
        let b = n.modality.badge();
        if !mod_list.contains(&b) {
            mod_list.push(b);
        }
    }
    let right_legend = format!(
        " Modalities: [{}] · Pipes: {} · [f/i/w/g/b]:view ",
        mod_list.join("+"),
        snap.edges.len()
    );

    let (left, right) = super::board_title(" ❖ WORKFLOW ", right_legend, area.width, snap, theme);
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(outer_bdr))
        .style(Style::default().bg(deck_bg).fg(theme.fg))
        .title_top(left)
        .title_top(right);

    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    if inner.height < 5 || inner.width < 40 {
        return;
    }

    let pipe_gutter_w: u16 = if inner.width >= 145 { 5 } else { 3 };
    let sink_w: u16 = if inner.width >= 150 { 13 } else { 0 };
    let n_cols = columns.len();

    let mut constraints = Vec::with_capacity(n_cols * 2 + 1);
    for idx in 0..n_cols {
        constraints.push(Constraint::Fill(1));
        if idx + 1 < n_cols || sink_w > 0 {
            constraints.push(Constraint::Length(pipe_gutter_w));
        }
    }
    if sink_w > 0 {
        constraints.push(Constraint::Length(sink_w));
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(inner);

    let mut chunk_cursor = 0usize;
    for (c_i, col) in columns.iter().enumerate() {
        if chunk_cursor < chunks.len() {
            render_workflow_stage_column(frame, chunks[chunk_cursor], col, theme);
            chunk_cursor += 1;
        }
        if (c_i + 1 < n_cols || sink_w > 0) && chunk_cursor < chunks.len() {
            render_pipe_connector_gutter(
                frame,
                chunks[chunk_cursor],
                &col.column_pipe,
                col.stage,
                theme,
            );
            chunk_cursor += 1;
        }
    }

    if sink_w > 0 && chunk_cursor < chunks.len() {
        render_main_sink_node(frame, chunks[chunk_cursor], snap, theme);
    }
}

fn render_workflow_stage_column(
    frame: &mut Frame,
    area: Rect,
    col: &WorkflowStageColumn<'_>,
    theme: &ThemePalette,
) {
    if area.width < 10 || area.height < 4 {
        return;
    }

    let stage_col = stage_color_themed(col.stage, theme);
    let col_bg = if theme.is_light {
        Color::Rgb(249, 247, 241)
    } else {
        Color::Rgb(17, 22, 33)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_muted))
        .style(Style::default().bg(col_bg).fg(theme.fg))
        .title_top(Line::from(vec![Span::styled(
            format!(
                " {} ",
                truncate_to_width(&col.gate_header, area.width.saturating_sub(4) as usize)
            ),
            Style::default().fg(stage_col).add_modifier(Modifier::BOLD),
        )]));

    let body = block.inner(area);
    frame.render_widget(block, area);

    if body.height == 0 || body.width < 8 {
        return;
    }

    let w = body.width as usize;
    let max_rows = body.height as usize;
    let rows_per_node = if col.nodes.len() * 3 <= max_rows {
        3
    } else if col.nodes.len() * 2 <= max_rows {
        2
    } else {
        1
    };

    let max_vis = if rows_per_node == 1 && col.nodes.len() > max_rows {
        max_rows.saturating_sub(1).max(1)
    } else {
        (max_rows / rows_per_node).max(1)
    };

    let mut lines: Vec<Line<'static>> = Vec::with_capacity(max_rows);
    for node in col.nodes.iter().take(max_vis) {
        append_workflow_port_node(&mut lines, node, w, rows_per_node, theme);
    }

    let hidden = col.nodes.len().saturating_sub(max_vis);
    if hidden > 0 && lines.len() < max_rows {
        lines.push(Line::from(vec![Span::styled(
            format!(" +{hidden} parallel nodes…"),
            Style::default()
                .fg(theme.fg_muted)
                .add_modifier(Modifier::ITALIC),
        )]));
    }

    frame.render_widget(Paragraph::new(lines), body);
}

fn append_workflow_port_node(
    lines: &mut Vec<Line<'static>>,
    n: &WorkflowPortNode<'_>,
    w: usize,
    rows_per_node: usize,
    theme: &ThemePalette,
) {
    let mod_col = n.alert.map_or_else(
        || modality_badge_color(n.output_modality, theme),
        |a| crate::ui::alert_color(a, theme),
    );
    let bdr_col = if n.alert.is_some() {
        mod_col
    } else if n.is_key_gate {
        theme.key_gate_fg()
    } else if matches!(n.lane, FlowLane::VerifyingHandoff) {
        theme.sync_fg()
    } else if n.lane == FlowLane::MergedDone {
        theme.ok
    } else {
        theme.border_muted
    };
    let bdr_s = Style::default().fg(bdr_col);
    let in_glyph = if n.input_port.is_some() { "◉" } else { "○" };
    let out_glyph = match n.lane {
        FlowLane::MergedDone | FlowLane::VerifyingHandoff => "◉",
        FlowLane::InProgress => "◈",
        FlowLane::Blocked => "○",
    };

    if rows_per_node >= 3 && w >= 16 {
        // Keep the task name when a narrow node cannot fit the full status.
        let mod_tag = match n.alert {
            Some(a) if w < 9 + n.task.short.len() + a.label().len() => a.symbol().to_owned(),
            Some(a) => a.label().to_owned(),
            None if w < 26 => n.glyph.to_owned(),
            None => format!("[{}]", n.output_modality.badge()),
        };
        let fixed_exact = 6 + display_width(&mod_tag);
        let head_budget = w.saturating_sub(fixed_exact + 1).max(4);
        let mark = if n.is_key_gate {
            "★"
        } else if n.is_focused {
            "▸"
        } else {
            ""
        };
        let head_txt = truncate_to_width(&format!(" {mark}{}", n.task.short), head_budget);
        let head_w = display_width(&head_txt);
        let dash_fill = w.saturating_sub(fixed_exact + head_w);

        lines.push(Line::from(vec![
            Span::styled("╭", bdr_s),
            Span::styled(in_glyph, Style::default().fg(theme.accent_secondary)),
            Span::styled(
                head_txt,
                Style::default()
                    .fg(if n.is_key_gate {
                        theme.key_gate_fg()
                    } else {
                        theme.fg_bright
                    })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {} ", "─".repeat(dash_fill)), bdr_s),
            Span::styled(
                mod_tag,
                Style::default().fg(mod_col).add_modifier(Modifier::BOLD),
            ),
            Span::styled(out_glyph, Style::default().fg(mod_col)),
            Span::styled("╮", bdr_s),
        ]));

        // Row 2: Typed I/O Dataflow Contract (`│ in:rfc.md ▸ out:segment.rs (+84) │`)
        let inner_w = w.saturating_sub(4).max(4);
        let io_summary = match n.input_port {
            Some((in_mod, _, in_art)) => format!(
                "{}:{} ▸ {} ({})",
                in_mod.icon(),
                stem_short(in_art),
                stem_short(n.output_artifact),
                n.telemetry.compact_badge()
            ),
            None => format!(
                "SRC ▸ {} ({})",
                n.output_artifact,
                n.telemetry.compact_badge()
            ),
        };
        let io_summary = if let Some(alert) = n.alert
            && w < 9 + n.task.short.len() + alert.label().len()
        {
            format!("{} · {}", alert.label(), alert.detail())
        } else if let Some(alert) = n.alert {
            format!(
                "{} {}",
                if matches!(alert, crate::sim::TaskAlert::Blocked(_)) {
                    "←"
                } else {
                    "·"
                },
                alert.detail()
            )
        } else {
            io_summary
        };
        let io_trunc = truncate_to_width(&io_summary, inner_w);
        let pad = " ".repeat(inner_w.saturating_sub(display_width(&io_trunc)));
        lines.push(Line::from(vec![
            Span::styled("│ ", bdr_s),
            Span::styled(io_trunc, Style::default().fg(theme.fg)),
            Span::raw(pad),
            Span::styled(" │", bdr_s),
        ]));

        // Row 3: Progressive Pipe Bottom Rail (`╰━━━━✦╌╌╌╯`)
        lines.push(workflow_bottom_pipe_line(
            &n.pipe_state,
            w,
            bdr_s,
            mod_col,
            theme,
        ));
    } else if rows_per_node == 2 {
        let l1 = truncate_to_width(
            &format!(
                "{in_glyph} {} {}",
                n.task.short,
                n.alert.map_or(n.output_modality.badge(), |a| a.label())
            ),
            w,
        );
        let l2 = if let Some(alert) = n.alert {
            truncate_to_width(alert.detail(), w)
        } else {
            truncate_to_width(
                &format!(
                    "  ▸ {} ({})",
                    stem_short(n.output_artifact),
                    n.telemetry.compact_badge()
                ),
                w,
            )
        };
        lines.push(Line::from(vec![Span::styled(
            l1,
            Style::default().fg(mod_col).add_modifier(Modifier::BOLD),
        )]));
        lines.push(Line::from(vec![Span::styled(
            l2,
            Style::default().fg(theme.fg_muted),
        )]));
    } else {
        let strip = truncate_to_width(
            &format!(
                "{} {}",
                n.alert.map_or(in_glyph, |a| a.label()),
                n.task.short
            ),
            w,
        );
        lines.push(Line::from(vec![Span::styled(
            strip,
            Style::default().fg(mod_col),
        )]));
    }
}

fn workflow_bottom_pipe_line(
    pipe: &EdgeFlowState,
    w: usize,
    bdr_s: Style,
    mod_col: Color,
    theme: &ThemePalette,
) -> Line<'static> {
    let inner = w.saturating_sub(2);
    if inner < 4 {
        return Line::from(vec![Span::styled("╰──╯", bdr_s)]);
    }
    match pipe {
        EdgeFlowState::Locked => Line::from(vec![
            Span::styled("╰", bdr_s),
            Span::styled("─".repeat(inner), Style::default().fg(theme.ok)),
            Span::styled("╯", bdr_s),
        ]),
        EdgeFlowState::Dormant => Line::from(vec![
            Span::styled("╰", bdr_s),
            Span::styled("╌".repeat(inner), Style::default().fg(theme.fg_dim)),
            Span::styled("╯", bdr_s),
        ]),
        EdgeFlowState::Growing {
            reach, is_key_gate, ..
        } => {
            let col = if *is_key_gate {
                theme.key_gate_fg()
            } else {
                mod_col
            };
            let tip = ((reach.clamp(0.0, 1.0) * (inner.saturating_sub(1) as f32)).round() as usize)
                .min(inner - 1);
            Line::from(vec![
                Span::styled("╰", bdr_s),
                Span::styled("━".repeat(tip), Style::default().fg(col)),
                Span::styled("✦", Style::default().fg(col).add_modifier(Modifier::BOLD)),
                Span::styled(
                    "╌".repeat(inner.saturating_sub(tip + 1)),
                    Style::default().fg(theme.fg_dim),
                ),
                Span::styled("╯", bdr_s),
            ])
        }
        EdgeFlowState::Sprinting { reach, .. } => {
            let col = theme.sync_fg();
            let tip = ((reach.clamp(0.0, 1.0) * (inner.saturating_sub(1) as f32)).round() as usize)
                .min(inner - 1);
            Line::from(vec![
                Span::styled("╰", bdr_s),
                Span::styled("═".repeat(tip), Style::default().fg(col)),
                Span::styled("✦", Style::default().fg(col).add_modifier(Modifier::BOLD)),
                Span::styled(
                    "╌".repeat(inner.saturating_sub(tip + 1)),
                    Style::default().fg(theme.fg_dim),
                ),
                Span::styled("╯", bdr_s),
            ])
        }
    }
}

fn render_pipe_connector_gutter(
    frame: &mut Frame,
    area: Rect,
    pipe: &EdgeFlowState,
    stage: crate::content::PipelineStage,
    theme: &ThemePalette,
) {
    if area.width < 2 || area.height < 3 {
        return;
    }
    let mid_y = area.height / 2;
    let w = area.width as usize;
    let (wire_txt, style) = match pipe {
        EdgeFlowState::Sprinting { .. } => (
            if w >= 5 {
                "══✦═▶"
            } else {
                "═✦▶"
            },
            Style::default()
                .fg(theme.sync_fg())
                .add_modifier(Modifier::BOLD),
        ),
        EdgeFlowState::Growing { is_key_gate, .. } => {
            let col = if *is_key_gate {
                theme.key_gate_fg()
            } else {
                stage_color_themed(stage, theme)
            };
            (
                if w >= 5 {
                    "━━✦╌▶"
                } else {
                    "━✦▶"
                },
                Style::default().fg(col).add_modifier(Modifier::BOLD),
            )
        }
        EdgeFlowState::Locked => (
            if w >= 5 {
                "════▶"
            } else {
                "══▶"
            },
            Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
        ),
        EdgeFlowState::Dormant => (
            if w >= 5 {
                "╌╌╌╌▶"
            } else {
                "╌╌▶"
            },
            Style::default().fg(theme.fg_dim),
        ),
    };

    let mut lines = Vec::with_capacity(area.height as usize);
    for r in 0..area.height {
        if r == mid_y {
            lines.push(Line::from(vec![Span::styled(wire_txt, style)]));
        } else {
            lines.push(Line::raw(""));
        }
    }
    frame.render_widget(Paragraph::new(lines), area);
}

fn render_main_sink_node(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 8 || area.height < 5 {
        return;
    }
    let bdr = if snap.converging_to_main || snap.pulse_flare > 0.4 {
        theme.ok
    } else {
        theme.key_gate_fg()
    };
    let sink_bg = if theme.is_light {
        Color::Rgb(238, 245, 240)
    } else {
        Color::Rgb(14, 24, 24)
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(bdr))
        .style(Style::default().bg(sink_bg).fg(theme.fg))
        .title_top(Line::from(vec![Span::styled(
            " ◈ SINK ",
            Style::default().fg(bdr).add_modifier(Modifier::BOLD),
        )]));

    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height < 2 {
        return;
    }

    let lines = vec![
        Line::raw(""),
        Line::from(vec![Span::styled(
            " ◉ MAIN",
            Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            format!(" #{}✓", snap.commits_landed),
            Style::default().fg(theme.key_gate_fg()),
        )]),
        Line::from(vec![Span::styled(
            format!(" {}/{} ok", snap.done_count, snap.nodes.len()),
            Style::default().fg(theme.fg_muted),
        )]),
    ];
    frame.render_widget(Paragraph::new(lines), inner);
}

fn stem_short(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
