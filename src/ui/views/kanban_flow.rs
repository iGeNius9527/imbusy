use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::{
    collab::{
        CollabNode, CollabPerspective, CollabSnapshot, CollabStageLayout, CollabView, FlowLane,
        NodeLifecycle,
    },
    content::AgentModality,
    theme::ThemePalette,
    ui::{loom::stage_color_themed, truncate_to_width},
};

/// **Experiment 3 — Agile Sprint Kanban Flow Board (`kanban`)**:
/// Visualizes the exact same causal multi-agent workflow as a live 4-Column Engineering War-Room
/// Kanban Board (`◷ BLOCKED` → `★ IN PROGRESS` → `↯ VERIFY & HANDOFF` → `✓ LOCKED / READY`)
/// above the live scrolling task reports!
pub struct KanbanFlowView;

impl CollabView for KanbanFlowView {
    fn id(&self) -> &'static str {
        "kanban"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["flow", "kanban-flow", "sprint"]
    }

    fn quick_toggle_key(&self) -> Option<char> {
        Some('w')
    }

    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::TaskCentric
    }

    fn short_label(&self) -> &'static str {
        "kanban-flow"
    }

    fn topology_tag(&self) -> &'static str {
        "4-Lane Deck"
    }

    fn title(&self) -> &'static str {
        "Agile Sprint Kanban Flow"
    }

    fn description(&self) -> &'static str {
        "4-column engineering war-room Kanban board (Blocked -> In Progress -> Handoff -> Merged)"
    }

    fn stage_layout(&self, stage_rect: Rect, _agent_count: usize) -> CollabStageLayout {
        if stage_rect.height >= 16 && stage_rect.width >= 60 {
            let height = (stage_rect.height * 46 / 100).clamp(11, 24);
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
        render_kanban_board(frame, collab_rect, snapshot, theme);
    }
}

fn render_kanban_board(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 48 || area.height < 8 {
        return;
    }

    let outer_bdr = if snap.pulse_flare > 0.4 {
        theme.sync_fg()
    } else {
        theme.border_focus
    };

    let board_bg = if theme.is_light {
        Color::Rgb(241, 238, 230)
    } else {
        Color::Rgb(15, 18, 28)
    };

    let mut lane_buckets: [Vec<&CollabNode<'_>>; 4] =
        [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for node in &snap.nodes {
        let l_idx = match node.lane {
            FlowLane::Blocked => 0,
            FlowLane::InProgress => 1,
            FlowLane::VerifyingHandoff => 2,
            FlowLane::MergedDone => 3,
        };
        lane_buckets[l_idx].push(node);
    }

    // Sort cards within each lane so Key Gatekeepers & Focused Agent always appear at the top!
    for bucket in &mut lane_buckets {
        bucket.sort_by_key(|n| {
            (
                n.alert.is_none(),
                !n.is_key_gate(),
                !n.is_focused,
                n.topological_depth,
                n.slot_id,
            )
        });
    }

    let summary_counts = format!(
        " ◷:{}  ★:{}  ↯:{}  ✓:{} · [w/g/b]:view ",
        lane_buckets[0].len(),
        lane_buckets[1].len(),
        lane_buckets[2].len(),
        lane_buckets[3].len(),
    );

    let (left, right) = super::board_title(
        " ❖ SPRINT KANBAN FLOW ",
        summary_counts,
        area.width,
        snap,
        theme,
    );
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(outer_bdr))
        .style(Style::default().bg(board_bg).fg(theme.fg))
        .title_top(left)
        .title_top(right);

    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    if inner.height < 5 || inner.width < 40 {
        return;
    }

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
            Constraint::Ratio(1, 4),
        ])
        .split(inner);

    for (lane_idx, lane) in FlowLane::ALL.into_iter().enumerate() {
        render_kanban_lane(
            frame,
            cols[lane_idx],
            lane,
            &lane_buckets[lane_idx],
            snap,
            theme,
        );
    }
}

fn render_kanban_lane(
    frame: &mut Frame,
    area: Rect,
    lane: FlowLane,
    cards: &[&CollabNode<'_>],
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 10 || area.height < 4 {
        return;
    }

    let (lane_accent, lane_bg) = match lane {
        FlowLane::Blocked => (
            theme.wait_fg(),
            if theme.is_light {
                Color::Rgb(246, 244, 238)
            } else {
                Color::Rgb(18, 21, 32)
            },
        ),
        FlowLane::InProgress => (
            theme.key_gate_fg(),
            if theme.is_light {
                Color::Rgb(252, 250, 244)
            } else {
                Color::Rgb(21, 24, 37)
            },
        ),
        FlowLane::VerifyingHandoff => (
            theme.sync_fg(),
            if theme.is_light {
                Color::Rgb(242, 249, 245)
            } else {
                Color::Rgb(16, 25, 31)
            },
        ),
        FlowLane::MergedDone => (
            theme.ok,
            if theme.is_light {
                Color::Rgb(244, 248, 244)
            } else {
                Color::Rgb(16, 23, 27)
            },
        ),
    };

    let lane_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_muted))
        .style(Style::default().bg(lane_bg).fg(theme.fg))
        .title_top(Line::from(vec![
            Span::styled(
                format!(" {} ", lane.title()),
                Style::default()
                    .fg(lane_accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("({}) ", cards.len()),
                Style::default()
                    .fg(theme.fg_bright)
                    .add_modifier(Modifier::BOLD),
            ),
        ]));

    let body = lane_block.inner(area);
    frame.render_widget(lane_block, area);

    if body.height == 0 || body.width < 8 {
        return;
    }

    let w = body.width as usize;
    let max_rows = body.height as usize;
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(max_rows);

    if cards.is_empty() {
        let placeholder = match lane {
            FlowLane::Blocked => "  All clear — zero blocked tasks",
            FlowLane::InProgress => "  Awaiting wave handoff…",
            FlowLane::VerifyingHandoff => "  No active handoff sprint",
            FlowLane::MergedDone => "  No locked gates in wave yet",
        };
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![Span::styled(
            truncate_to_width(placeholder, w),
            Style::default()
                .fg(theme.fg_dim)
                .add_modifier(Modifier::ITALIC),
        )]));
    } else {
        // Reserve 1 bottom row in MergedDone for the mainline convergence commit summary if space permits
        let reserve_footer =
            usize::from(lane == FlowLane::MergedDone && !snap.bundles.is_empty() && max_rows >= 6);
        let avail_card_rows = max_rows.saturating_sub(reserve_footer);

        // Adaptive card density: 3-row boxed cards when roomy, 2-row or 1-row compact strips when dense (14..20 agents)
        let rows_per_card = if cards.len() * 3 <= avail_card_rows {
            3
        } else if cards.len() * 2 <= avail_card_rows {
            2
        } else {
            1
        };

        let max_visible_cards = if rows_per_card == 1 && cards.len() > avail_card_rows {
            avail_card_rows.saturating_sub(1).max(1)
        } else {
            (avail_card_rows / rows_per_card).max(1)
        };

        for node in cards.iter().take(max_visible_cards) {
            append_kanban_card(&mut lines, node, w, rows_per_card, theme);
        }

        let hidden = cards.len().saturating_sub(max_visible_cards);
        if hidden > 0 && lines.len() < avail_card_rows {
            lines.push(Line::from(vec![Span::styled(
                format!("  +{hidden} more agents in lane…"),
                Style::default()
                    .fg(theme.fg_muted)
                    .add_modifier(Modifier::ITALIC),
            )]));
        }
    }

    // In `MergedDone` lane, pin the latest Sacred Mainline merge bundle at the bottom!
    if lane == FlowLane::MergedDone
        && let Some(bundle) = snap.bundles.back()
        && lines.len() < max_rows
    {
        while lines.len() + 1 < max_rows {
            lines.push(Line::raw(""));
        }
        let footer = format!(
            "◈ [{}] wave #{} → main +{}✓",
            bundle.commit_hash, bundle.weave_id, bundle.tests_delta
        );
        lines.push(Line::from(vec![Span::styled(
            truncate_to_width(&footer, w),
            Style::default()
                .fg(theme.sync_fg())
                .add_modifier(Modifier::BOLD),
        )]));
    }

    frame.render_widget(Paragraph::new(lines), body);
}

fn append_kanban_card(
    lines: &mut Vec<Line<'static>>,
    node: &CollabNode<'_>,
    w: usize,
    rows_per_card: usize,
    theme: &ThemePalette,
) {
    let p_acc = theme.adapt_accent(node.accent);
    let stage_col = node.alert.map_or_else(
        || stage_color_themed(node.stage, theme),
        |a| crate::ui::alert_color(a, theme),
    );
    let bdr_col = if node.alert.is_some() {
        stage_col
    } else if node.is_key_gate() {
        theme.key_gate_fg()
    } else if node.is_focused {
        p_acc
    } else {
        theme.border_muted
    };
    let bdr_s = Style::default().fg(bdr_col);
    let focus_mark = if node.is_focused {
        "▸"
    } else if node.is_key_gate() {
        "★"
    } else {
        " "
    };

    if rows_per_card >= 3 && w >= 18 {
        let gate_tag = if let Some(a) = node.alert {
            a.label()
        } else if node.modality == AgentModality::Code {
            node.cli_cmd
        } else {
            node.modality.badge()
        };
        let gate_tag = if node.alert.is_none() && w < 8 + node.task.short.len() + gate_tag.len() {
            node.glyph
        } else {
            gate_tag
        };
        let fixed_overhead = 6 + unicode_width::UnicodeWidthStr::width(gate_tag);
        let head_budget = w.saturating_sub(fixed_overhead + 1).max(4);
        let head_txt = truncate_to_width(
            &format!(
                "{focus_mark}{}",
                node.task.fitting(head_budget.saturating_sub(1))
            ),
            head_budget,
        );
        let head_w = unicode_width::UnicodeWidthStr::width(head_txt.as_str());
        let dash_fill = w.saturating_sub(fixed_overhead + head_w);

        lines.push(Line::from(vec![
            Span::styled("╭─", bdr_s),
            Span::styled(
                head_txt,
                Style::default()
                    .fg(if node.is_key_gate() {
                        theme.key_gate_fg()
                    } else {
                        p_acc
                    })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {} ", "─".repeat(dash_fill)), bdr_s),
            Span::styled(
                gate_tag,
                Style::default().fg(stage_col).add_modifier(Modifier::BOLD),
            ),
            Span::styled("─╮", bdr_s),
        ]));

        // Row 2: Live Causal Detail Line (`│ ... │`)
        let inner_w = w.saturating_sub(4).max(4);
        let (detail_txt, detail_col) = card_detail_text(node, inner_w, theme);
        let det_w = unicode_width::UnicodeWidthStr::width(detail_txt.as_str());
        let pad = " ".repeat(inner_w.saturating_sub(det_w));

        lines.push(Line::from(vec![
            Span::styled("│ ", bdr_s),
            Span::styled(detail_txt, Style::default().fg(detail_col)),
            Span::raw(pad),
            Span::styled(" │", bdr_s),
        ]));

        // Row 3: Progressive Wire Bottom Border (`╰━━━━━━✦╌╌╌╌╯` — zero numeric %, pure progressive filament!)
        lines.push(card_progressive_bottom_wire(node, w, bdr_s, theme));
    } else if rows_per_card == 2 {
        let head = truncate_to_width(
            &format!(
                "{focus_mark}{}  {}",
                node.task.short,
                node.alert.map_or(node.cli_cmd, |a| a.label())
            ),
            w,
        );
        let (detail_txt, detail_col) = card_detail_text(node, w.saturating_sub(2), theme);
        lines.push(Line::from(vec![Span::styled(
            head,
            Style::default().fg(p_acc).add_modifier(Modifier::BOLD),
        )]));
        lines.push(Line::from(vec![
            Span::styled("  ", Style::default().fg(theme.fg_dim)),
            Span::styled(detail_txt, Style::default().fg(detail_col)),
        ]));
    } else {
        // Ultra-dense 1-row strip (for 16..=20 agent swarms)
        let compact = truncate_to_width(
            &format!(
                "{focus_mark}{} {} · {}",
                node.alert.map_or(node.glyph, |a| a.label()),
                node.task.short,
                node.cli_cmd
            ),
            w,
        );
        lines.push(Line::from(vec![Span::styled(
            compact,
            Style::default()
                .fg(if node.is_key_gate() {
                    theme.key_gate_fg()
                } else {
                    p_acc
                })
                .add_modifier(if node.is_key_gate() || node.is_focused {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        )]));
    }
}

fn card_detail_text(node: &CollabNode<'_>, budget: usize, theme: &ThemePalette) -> (String, Color) {
    if let Some(alert) = node.alert {
        let prefix = if matches!(alert, crate::sim::TaskAlert::Blocked(_)) {
            "← "
        } else {
            ""
        };
        return (
            truncate_to_width(&format!("{prefix}{}", alert.detail()), budget),
            crate::ui::alert_color(alert, theme),
        );
    }
    match &node.lifecycle {
        NodeLifecycle::Blocked {
            expected_artifact, ..
        } => (
            truncate_to_width(&format!("◷ Waiting for {expected_artifact}"), budget),
            theme.wait_fg(),
        ),
        NodeLifecycle::Receiving {
            from_slot,
            from_handle,
            artifact,
            ..
        } => (
            truncate_to_width(
                &format!("↯ Recv {artifact} ← #{from_slot:02} {from_handle}"),
                budget,
            ),
            theme.sync_fg(),
        ),
        NodeLifecycle::Working {
            is_key_gate: true,
            downstream_blocked,
            is_finishing_sprint,
            ..
        } => {
            if *is_finishing_sprint {
                (
                    truncate_to_width(
                        &format!(
                            "↯ Sprinting {} → waking {downstream_blocked}",
                            node.short_file
                        ),
                        budget,
                    ),
                    theme.sync_fg(),
                )
            } else if *downstream_blocked > 0 {
                (
                    truncate_to_width(
                        &format!(
                            "{} {} {} → blocks {downstream_blocked}",
                            node.spinner,
                            node.phase.badge(),
                            node.short_file
                        ),
                        budget,
                    ),
                    theme.fg_bright,
                )
            } else {
                (
                    truncate_to_width(
                        &format!(
                            "{} {} {} → main",
                            node.spinner,
                            node.phase.badge(),
                            node.short_file
                        ),
                        budget,
                    ),
                    theme.fg_bright,
                )
            }
        }
        NodeLifecycle::Working {
            is_key_gate: false, ..
        } => (
            truncate_to_width(
                &format!(
                    "{} {} {} ({})",
                    node.spinner,
                    node.phase.badge(),
                    node.short_file,
                    node.telemetry.compact_badge()
                ),
                budget,
            ),
            theme.fg,
        ),
        NodeLifecycle::Completed {
            artifact,
            unlocked_count,
        } => {
            let s = if *unlocked_count > 0 {
                format!("✓ {artifact} (woke {unlocked_count})")
            } else {
                format!("✓ {artifact} → main ready")
            };
            (truncate_to_width(&s, budget), theme.ok)
        }
    }
}

/// Renders the card's bottom border as a live progressive causal wire (`╰━━━━━✦╌╌╌╯`).
fn card_progressive_bottom_wire(
    node: &CollabNode<'_>,
    w: usize,
    bdr_s: Style,
    theme: &ThemePalette,
) -> Line<'static> {
    let inner = w.saturating_sub(2);
    if inner < 4 {
        return Line::from(vec![Span::styled("╰──╯", bdr_s)]);
    }

    match &node.lifecycle {
        NodeLifecycle::Completed { .. } => Line::from(vec![
            Span::styled("╰", bdr_s),
            Span::styled("─".repeat(inner), Style::default().fg(theme.ok)),
            Span::styled("╯", bdr_s),
        ]),
        NodeLifecycle::Working {
            is_key_gate,
            reach,
            is_finishing_sprint,
            ..
        } => {
            let wire_col = if *is_finishing_sprint {
                theme.sync_fg()
            } else if *is_key_gate {
                theme.key_gate_fg()
            } else {
                theme.adapt_accent(node.accent)
            };
            build_wire_border_line(inner, *reach, wire_col, bdr_s, theme)
        }
        NodeLifecycle::Receiving { transfer_reach, .. } => {
            build_wire_border_line(inner, *transfer_reach, theme.sync_fg(), bdr_s, theme)
        }
        NodeLifecycle::Blocked { upstream_reach, .. } => {
            build_wire_border_line(inner, *upstream_reach, theme.wait_fg(), bdr_s, theme)
        }
    }
}

fn build_wire_border_line(
    inner: usize,
    reach: f32,
    wire_col: Color,
    bdr_s: Style,
    theme: &ThemePalette,
) -> Line<'static> {
    let tip_idx = ((reach.clamp(0.0, 1.0) * (inner.saturating_sub(1) as f32)).round() as usize)
        .min(inner - 1);
    let lit = "━".repeat(tip_idx);
    let unlit = "╌".repeat(inner.saturating_sub(tip_idx + 1));
    Line::from(vec![
        Span::styled("╰", bdr_s),
        Span::styled(lit, Style::default().fg(wire_col)),
        Span::styled(
            "✦",
            Style::default().fg(wire_col).add_modifier(Modifier::BOLD),
        ),
        Span::styled(unlit, Style::default().fg(theme.fg_dim)),
        Span::styled("╯", bdr_s),
    ])
}
